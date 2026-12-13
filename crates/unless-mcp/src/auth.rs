//! Laravel authenticates the owner. The OAuth package handles MCP grants.
use crate::Setup;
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
pub struct Owner {
    pub provider: social::Provider,
    subject: String,
}

impl Owner {
    pub fn parse(subject: String) -> Setup<Self> {
        let Some((name, id)) = subject.split_once(':') else {
            return Err("Set UNLESS_OWNER to github:<id> or google:<id>".into());
        };
        if !matches!(name, "github" | "google")
            || id.is_empty()
            || !id.bytes().all(|b| b.is_ascii_digit())
        {
            return Err("Expected github:<numeric id> or google:<numeric id>".into());
        }
        Ok(Self {
            provider: social::Provider::new(name.to_owned()),
            subject,
        })
    }

    pub fn path(&self) -> String {
        format!("/auth/{}/callback", self.provider.as_str())
    }

    pub async fn callback(&self, session: Session) -> laravel::Result<Response> {
        let Some(return_to) = session.pull::<String>("authorization") else {
            return Ok(StatusCode::BAD_REQUEST.into_response());
        };
        #[cfg(test)]
        let _mock = social::fake().with(&self.provider, social::User::fake("1234"));
        let user = social::user(&self.provider).await?;
        session.invalidate()?;
        if format!("{}:{}", user.provider.as_str(), user.id) != self.subject {
            return Ok((
                StatusCode::FORBIDDEN,
                "This account does not own this graph.",
            )
                .into_response());
        }
        session.put("owner", &self.subject);
        Ok(Redirect::to(&return_to).into_response())
    }
}

fn session(parts: &Parts) -> &Session {
    parts.extensions.get().expect("Laravel web session")
}

#[async_trait]
impl AuthorizeApp for Owner {
    async fn viewer(&self, parts: &mut Parts) -> Option<Viewer> {
        let subject = session(parts).get::<String>("owner")?;
        (subject == self.subject).then_some(Viewer {
            subject,
            just_signed_up: false,
        })
    }

    async fn sign_in(&self, parts: &mut Parts, return_to: String, _: &Client) -> Response {
        session(parts).put("authorization", return_to);
        Redirect::to("/auth/redirect").into_response()
    }

    async fn consent_page(&self, parts: &mut Parts, page: ConsentPage) -> Response {
        let page = view(
            "unless::consent",
            data! {
                about => page.about,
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
        session(parts).forget("owner");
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

pub struct RequireOwner {
    pub verifier: ResourceVerifier<SqliteStorage>,
    pub owner: Owner,
}

impl Middleware for RequireOwner {
    async fn handle(
        &self,
        request: Request,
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
        laravel::abort_unless(
            grant.subject == self.owner.subject && grant.scopes.iter().any(|s| s == "mcp"),
            403,
        )?;
        let mut response = next.run(request).await;
        response.headers_mut().insert(
            "cache-control",
            axum::http::HeaderValue::from_static("no-store"),
        );
        Ok(response)
    }
}
