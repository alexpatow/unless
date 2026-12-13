//! Laravel route groups keep browser sessions separate from bearer requests.
use crate::{
    access::Member,
    auth::{Accounts, RequireMember},
    tools::Server,
};
use axum::{
    Extension, Json,
    extract::{Path, Request},
    http::StatusCode,
    response::{Html, IntoResponse, Response},
};
use laravel::view::{data, view};
use laravel::{container::Inject, routing::Router, session::Session};
use rmcp::transport::streamable_http_server::{
    StreamableHttpServerConfig, StreamableHttpService, session::never::NeverSessionManager,
};
use serde_json::Value;
use tower::ServiceExt;

use std::sync::Arc;

pub struct Endpoint {
    pub host: String,
    pub transport: StreamableHttpServerConfig,
}

/// The OAuth library supplies Tower services for protocol endpoints.
pub struct OAuth {
    pub protocol: axum::Router,
    pub consent: axum::Router,
}

pub fn web(route: &mut Router, callback_path: &str) {
    route.get("/auth/redirect", redirect);
    route.get(callback_path, callback);
    route.get("/oauth/authorize", authorize);
    route.post("/oauth/authorize", authorize);
}

pub fn api(route: &mut Router, guard: RequireMember) {
    route.get("/", about);
    route.get("/icon.png", icon);
    route.get("/healthz", health);
    route.get("/.well-known/oauth-authorization-server", oauth);
    route.get("/.well-known/oauth-protected-resource", oauth);
    route.get("/.well-known/oauth-protected-resource/mcp", oauth);
    for path in ["/oauth/register", "/oauth/token", "/oauth/revoke"] {
        route.post(path, oauth);
        route.options(path, oauth);
    }
    route.middleware(guard).group(|route| {
        route.any("/mcp", mcp);
        route.get("/claims/{id}", document);
    });
}

async fn about(endpoint: Inject<Endpoint>) -> Response {
    let page = view(
        "unless::about",
        data! {
            description => env!("CARGO_PKG_DESCRIPTION"),
            homepage => env!("CARGO_PKG_HOMEPAGE"),
            host => endpoint.host,
        },
    );
    match page.render() {
        Ok(html) => Html(html.to_string()).into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

async fn icon() -> Response {
    (
        [
            ("content-type", "image/png"),
            ("cache-control", "public, max-age=86400"),
        ],
        crate::tools::FLAG,
    )
        .into_response()
}

async fn health() -> &'static str {
    "ok"
}

async fn redirect(accounts: Inject<Accounts>) -> laravel::Result<laravel::http::Redirect> {
    laravel::auth::social::redirect(&accounts.provider)
}

async fn callback(accounts: Inject<Accounts>, session: Session) -> laravel::Result<Response> {
    accounts.callback(session).await
}

async fn authorize(oauth: Inject<OAuth>, session: Session, mut req: Request) -> Response {
    req.extensions_mut().insert(session);
    oauth.consent.clone().oneshot(req).await.unwrap()
}

async fn oauth(endpoints: Inject<OAuth>, req: Request) -> Response {
    endpoints.protocol.clone().oneshot(req).await.unwrap()
}

async fn mcp(
    endpoint: Inject<Endpoint>,
    Extension(member): Extension<Arc<Member>>,
    req: Request,
) -> Response {
    // Stateless HTTP binds the verified principal to this request only.
    let server = Server::new(member, Some(endpoint.host.clone()));
    let service = StreamableHttpService::new(
        move || Ok(server.clone()),
        Arc::new(NeverSessionManager::default()),
        endpoint.transport.clone(),
    );
    service.handle(req).await.into_response()
}

async fn document(
    endpoint: Inject<Endpoint>,
    Extension(member): Extension<Arc<Member>>,
    Path(id): Path<String>,
) -> std::result::Result<Json<Value>, StatusCode> {
    let server = Server::new(member, Some(endpoint.host.clone()));
    let result = server.cited(id).await;
    if result.is_error == Some(true) {
        return Err(StatusCode::NOT_FOUND);
    }
    result
        .structured_content
        .map(Json)
        .ok_or(StatusCode::INTERNAL_SERVER_ERROR)
}
