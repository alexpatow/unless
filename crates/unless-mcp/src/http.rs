//! Hosted transport. An external issuer handles login, consent and tokens.
//! All data routes share the same single-owner OAuth policy.
use super::Server;
use axum::{
    Json, Router,
    extract::{Path, State},
    http::{StatusCode, header},
    routing::get,
};
use oauth_resource_server::{
    KeyNaming, OAuthConfig, OAuthValidator,
    axum::{AuthLayer, metadata_router},
};
use rmcp::transport::streamable_http_server::{
    StreamableHttpServerConfig, StreamableHttpService, session::never::NeverSessionManager,
};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};
use std::{env, sync::Arc};
use unless_sqlite::{Error, Result, Store};

type Setup<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Search {
    pub query: String,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Fetch {
    pub id: String,
}

fn citation(host: Option<&str>, id: &str, title: &str) -> Result<Value> {
    let host = host.ok_or_else(|| Error::Invalid("citations require HTTP".into()))?;
    Ok(json!({"id":id,"title":title,"url":format!("https://{host}/claims/{id}")}))
}

pub fn search(store: &mut Store, host: Option<&str>, query: &str) -> Result<Value> {
    let graph = store.snapshot()?;
    let results = graph
        .search(query, 20)?
        .into_iter()
        .map(|(created, title)| {
            let id = format!("{created}-{}", graph.revision());
            citation(host, &id, &title)
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(json!({"results":results}))
}

pub fn fetch(store: &mut Store, host: Option<&str>, id: &str) -> Result<Value> {
    let (created, revision) = id
        .split_once('-')
        .and_then(|(c, r)| Some((c.parse().ok()?, r.parse().ok()?)))
        .ok_or_else(|| Error::Invalid("expected a search result id".into()))?;
    let snapshot = store.snapshot()?.citation(created, revision)?;
    let mut result = citation(host, id, &snapshot.claim.text)?;
    result["text"] = Value::String(serde_json::to_string_pretty(&snapshot)?);
    Ok(result)
}

async fn document(
    State(server): State<Server>,
    Path(id): Path<String>,
) -> std::result::Result<Json<Value>, StatusCode> {
    let host = server.host.clone();
    let result = server
        .run(move |store| fetch(store, host.as_deref(), &id))
        .await;
    if result.is_error == Some(true) {
        return Err(StatusCode::NOT_FOUND);
    }
    result
        .structured_content
        .map(Json)
        .ok_or(StatusCode::INTERNAL_SERVER_ERROR)
}

fn policy(host: &str, issuer: String, subject: String) -> Setup<OAuthConfig> {
    let domain = host.parse::<axum::http::uri::Authority>()?;
    if domain.host() != host || subject.trim().is_empty() {
        return Err("Expected a public hostname and the owner's OAuth subject".into());
    }
    let resource = format!("https://{host}/mcp");
    Ok(OAuthConfig {
        enabled: true,
        issuer,
        audience: resource.clone(),
        resource,
        required_scopes: vec!["unless".into()],
        required_claims: [("sub".into(), Value::String(subject))].into(),
        ..OAuthConfig::default()
    })
}

async fn router(store: Store, host: String, config: OAuthConfig) -> Setup<Router> {
    let resolved = config
        .resolve(KeyNaming::Dotted("oauth"))?
        .ok_or("OAuth required")?;
    let validator = Arc::new(OAuthValidator::new(&resolved)?);
    validator.refresh_now().await?;
    validator.spawn_background_refresh();
    let auth = AuthLayer::builder().oauth(validator.clone()).build()?;
    let transport = StreamableHttpServerConfig::default()
        .with_allowed_hosts([&host])
        .with_legacy_session_mode(false)
        .with_json_response(true)
        .with_max_request_body_bytes(1024 * 1024);
    let server = Server::new(store, Some(host));
    let handler = server.clone();
    let service = StreamableHttpService::new(
        move || Ok(handler.clone()),
        Arc::new(NeverSessionManager::default()),
        transport,
    );
    Ok(Router::new()
        .route_service("/mcp", service)
        .route("/claims/{id}", get(document))
        .with_state(server)
        .route_layer(auth)
        .merge(metadata_router(Some(validator)))
        .route("/healthz", get(|| async { "ok" }))
        .layer(axum::middleware::map_response(
            |mut response: axum::response::Response| async move {
                response.headers_mut().insert(
                    header::CACHE_CONTROL,
                    header::HeaderValue::from_static("no-store"),
                );
                response
            },
        )))
}

pub async fn serve(store: Store) -> Setup<()> {
    let host = env::var("UNLESS_HOST")
        .or_else(|_| env::var("RENDER_EXTERNAL_HOSTNAME"))
        .map_err(|_| "Set UNLESS_HOST outside Render")?;
    let issuer = env::var("UNLESS_ISSUER").map_err(|_| "Set UNLESS_ISSUER")?;
    let subject = env::var("UNLESS_SUBJECT").map_err(|_| "Set UNLESS_SUBJECT")?;
    let config = policy(&host, issuer, subject)?;
    let app = router(store, host, config).await?;
    let port: u16 = env::var("PORT").unwrap_or_else(|_| "8080".into()).parse()?;
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port)).await?;
    axum::serve(listener, app).await?;
    Ok(())
}

#[cfg(test)]
mod tests;
