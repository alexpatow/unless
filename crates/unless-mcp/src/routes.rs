//! Laravel route groups keep browser sessions separate from bearer requests.
use crate::{
    auth::{Owner, RequireOwner},
    citations,
    tools::Server,
};
use axum::{
    Json,
    extract::{Path, Request},
    http::StatusCode,
    response::{Html, IntoResponse, Response},
};
use laravel::view::{data, view};
use laravel::{container::Inject, routing::Router, session::Session};
use rmcp::transport::streamable_http_server::{
    StreamableHttpService, session::never::NeverSessionManager,
};
use serde_json::Value;
use tower::ServiceExt;

pub type Transport = StreamableHttpService<Server, NeverSessionManager>;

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

pub fn api(route: &mut Router, guard: RequireOwner) {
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

async fn about(server: Inject<Server>) -> Response {
    let page = view(
        "unless::about",
        data! {
            description => env!("CARGO_PKG_DESCRIPTION"),
            homepage => env!("CARGO_PKG_HOMEPAGE"),
            host => server.host.as_deref(),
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

async fn redirect(owner: Inject<Owner>) -> laravel::Result<laravel::http::Redirect> {
    laravel::auth::social::redirect(&owner.provider)
}

async fn callback(owner: Inject<Owner>, session: Session) -> laravel::Result<Response> {
    owner.callback(session).await
}

async fn authorize(oauth: Inject<OAuth>, session: Session, mut req: Request) -> Response {
    req.extensions_mut().insert(session);
    oauth.consent.clone().oneshot(req).await.unwrap()
}

async fn oauth(endpoints: Inject<OAuth>, req: Request) -> Response {
    endpoints.protocol.clone().oneshot(req).await.unwrap()
}

async fn mcp(transport: Inject<Transport>, req: Request) -> Response {
    transport.handle(req).await.into_response()
}

async fn document(
    server: Inject<Server>,
    Path(id): Path<String>,
) -> std::result::Result<Json<Value>, StatusCode> {
    let host = server.host.clone();
    let result = server
        .run(move |store| citations::fetch(store, host.as_deref(), &id))
        .await;
    if result.is_error == Some(true) {
        return Err(StatusCode::NOT_FOUND);
    }
    result
        .structured_content
        .map(Json)
        .ok_or(StatusCode::INTERNAL_SERVER_ERROR)
}
