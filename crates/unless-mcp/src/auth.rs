//! Laravel authenticates a member. The OAuth package handles MCP grants.
use crate::{Setup, access::Directory};
use async_trait::async_trait;
use axum::{
    http::{StatusCode, request::Parts},
    response::{Html, IntoResponse, Redirect, Response},
};
use laravel::view::{data, view};
use laravel::{
    auth::social,
    http::{Middleware, Next, Request},
    session::Session,
};
use oauth_provider::{Client, Provider, ResourceVerifier, Verify};
use oauth_provider_axum::{AuthorizeApp, ConsentPage, Decision, Viewer};
use oauth_provider_sqlite::SqliteStorage;
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode};
use std::{collections::HashMap, sync::Arc, time::Duration};

#[derive(Clone)]
pub struct Accounts {
    pub provider: social::Provider,
    pub directory: Arc<Directory>,
}

impl Accounts {
    pub fn new(directory: Directory) -> Self {
        Self {
            provider: social::Provider::new(directory.provider.clone()),
            directory: Arc::new(directory),
        }
    }

    pub fn path(&self) -> String {
        format!("/auth/{}/callback", self.provider.as_str())
    }

    pub async fn callback(&self, session: Session) -> laravel::Result<Response> {
        let Some(return_to) = session.pull::<String>("authorization") else {
            return Ok(StatusCode::BAD_REQUEST.into_response());
        };
        let user = social::user(&self.provider).await?;
        session.invalidate()?;
        let subject = format!("{}:{}", user.provider.as_str(), user.id);
        if self.directory.get(&subject).is_none() {
            return Ok((
                StatusCode::FORBIDDEN,
                "This account has no membership on this server.",
            )
                .into_response());
        }
        session.put("member", &subject);
        Ok(Redirect::to(&return_to).into_response())
    }
}

fn session(parts: &Parts) -> &Session {
    parts.extensions.get().expect("Laravel web session")
}

#[async_trait]
impl AuthorizeApp for Accounts {
    async fn viewer(&self, parts: &mut Parts) -> Option<Viewer> {
        let subject = session(parts).get::<String>("member")?;
        self.directory.get(&subject)?;
        Some(Viewer {
            subject,
            just_signed_up: false,
        })
    }

    async fn sign_in(&self, parts: &mut Parts, return_to: String, _: &Client) -> Response {
        session(parts).put("authorization", return_to);
        Redirect::to("/auth/redirect").into_response()
    }

    async fn consent_page(&self, parts: &mut Parts, page: ConsentPage) -> Response {
        let Some(member) = self
            .viewer(parts)
            .await
            .and_then(|v| self.directory.get(&v.subject))
        else {
            return StatusCode::FORBIDDEN.into_response();
        };
        let workspaces = member
            .spaces
            .values()
            .map(|m| serde_json::json!({"name":m.space.name,"role":m.role}))
            .collect::<Vec<_>>();
        let page = view(
            "unless::consent",
            data! {
                about => page.about,
                member => member.actor.name,
                workspaces => workspaces,
                warning => page.warning,
                hidden => page.hidden,
                token => session(parts).token(),
            },
        );
        match page.render() {
            Ok(html) => Html(html.to_string()).into_response(),
            Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        }
    }

    async fn error_page(&self, _: &mut Parts, status: StatusCode, message: &str) -> Response {
        (status, message.to_owned()).into_response()
    }

    async fn decision(&self, parts: &mut Parts, form: &HashMap<String, String>) -> Decision {
        // Laravel's web group verifies the session CSRF token before this handler.
        let Some(viewer) = self.viewer(parts).await else {
            return Decision::Respond(StatusCode::FORBIDDEN.into_response());
        };
        session(parts).forget("member");
        if form.get("decision").is_some_and(|s| s == "approve") {
            Decision::Approve {
                subject: viewer.subject,
                scopes: None,
            }
        } else {
            Decision::Deny
        }
    }
}

pub type Grants = Provider<SqliteStorage>;

pub async fn grants(issuer: &str, options: SqliteConnectOptions) -> Setup<Arc<Grants>> {
    let pool = sqlx::sqlite::SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(
            options
                .create_if_missing(true)
                .journal_mode(SqliteJournalMode::Wal)
                .busy_timeout(Duration::from_secs(5)),
        )
        .await?;
    let storage = SqliteStorage::new(pool);
    storage.migrate().await?;
    let config = oauth_provider_mcp::mcp_config(issuer, &format!("{issuer}/oauth/authorize"))
        .with_service_name("Unless");
    let provider = Arc::new(
        Provider::new(config, storage)?.with_documents(oauth_provider_mcp::HttpDocuments::new()?),
    );

    Ok(provider)
}

pub struct RequireMember {
    pub verifier: ResourceVerifier<SqliteStorage>,
    pub directory: Arc<Directory>,
}

impl Middleware for RequireMember {
    async fn handle(
        &self,
        mut request: Request,
        next: Next,
    ) -> laravel::Result<laravel::http::Response> {
        use laravel::http::Response;
        let grant = match self.verifier.verify(request.bearer_token()).await {
            Ok(grant) => grant,
            Err(refusal) => {
                return Ok(Response::from_http(oauth_provider_axum::refused(
                    &self.verifier,
                    &refusal,
                )));
            }
        };
        laravel::abort_unless(grant.scopes.iter().any(|s| s == "mcp"), 403)?;
        let Some(member) = self.directory.get(&grant.subject) else {
            return Ok(Response::from_http(StatusCode::FORBIDDEN.into_response()));
        };
        request.extensions_mut().insert(member);
        let mut response = next.run(request).await;
        response.headers_mut().insert(
            "cache-control",
            axum::http::HeaderValue::from_static("no-store"),
        );
        Ok(response)
    }
}
