//! The hosted application. Stdio does not boot a web stack.
use crate::{
    Setup,
    auth::{self, Owner, RequireOwner},
    routes::{self, OAuth, Transport},
    tools::Server,
};
use laravel::{Application, crypt::Encrypter};
use oauth_provider::ResourceVerifier;
use rmcp::transport::streamable_http_server::{
    StreamableHttpServerConfig, session::never::NeverSessionManager,
};
use sqlx::sqlite::SqliteConnectOptions;
use std::{env, path::Path, sync::Arc};
use unless_sqlite::Store;

async fn application(
    store: Store,
    host: String,
    owner: Owner,
    options: SqliteConnectOptions,
) -> Setup<Application> {
    let domain = host.parse::<axum::http::uri::Authority>()?;
    if domain.host() != host {
        return Err("Expected a public hostname".into());
    }
    let transport = StreamableHttpServerConfig::default()
        .with_allowed_hosts([&host])
        .with_legacy_session_mode(false)
        .with_json_response(true)
        .with_max_request_body_bytes(1024 * 1024);
    let server = Server::new(store, Some(host.clone()));
    let handler = server.clone();
    let service = Transport::new(
        move || Ok(handler.clone()),
        Arc::new(NeverSessionManager::default()),
        transport,
    );

    let issuer = format!("https://{host}");
    let provider = auth::grants(&issuer, options).await?;
    let guard = RequireOwner {
        verifier: ResourceVerifier::new(provider.clone(), &format!("{issuer}/mcp")),
        owner: owner.clone(),
    };
    let endpoints = OAuth {
        protocol: oauth_provider_axum::endpoints(provider.clone()),
        consent: oauth_provider_axum::authorize(provider, Arc::new(owner.clone())),
    };
    let callback = owner.path();
    let web = Application::configure()
        .with_env(
            "GITHUB_REDIRECT_URI",
            format!("{issuer}/auth/github/callback"),
        )
        .with_env(
            "GOOGLE_REDIRECT_URI",
            format!("{issuer}/auth/google/callback"),
        )
        .with_env("APP_URL", issuer)
        .with_env("APP_NAME", "Unless")
        .with_env("APP_ENV", "production")
        .with_env("APP_DEBUG", "false")
        // A restart drops only pending sign-ins. Grants persist in SQLite.
        .with_env("APP_KEY", Encrypter::generate_key(Default::default()))
        .with_env("SESSION_DRIVER", "memory")
        .with_env("SESSION_LIFETIME", "10")
        .with_env("SESSION_SECURE_COOKIE", "true");
    #[cfg(test)]
    let web = web
        .with_env("GITHUB_CLIENT_ID", "test")
        .with_env("GITHUB_CLIENT_SECRET", "test")
        .with_env("GOOGLE_CLIENT_ID", "test")
        .with_env("GOOGLE_CLIENT_SECRET", "test");

    Ok(web
        .with_views(|views, _| {
            views.namespace("unless", laravel::embed!("resources/views"));
        })
        .with_services(move |services| {
            services.instance(owner);
            services.instance(server);
            services.instance(service);
            services.instance(endpoints);
        })
        .with_routing(move |routing, _| {
            routing.web(move |route| routes::web(route, &callback));
            routing.routes(move |route| routes::api(route, guard));
        })
        .create())
}

pub async fn serve(store: Store, db: &Path) -> Setup<()> {
    let host = env::var("UNLESS_HOST")
        .or_else(|_| env::var("RENDER_EXTERNAL_HOSTNAME"))
        .map_err(|_| "Set UNLESS_HOST outside Render")?;
    let owner = auth::Owner::parse(env::var("UNLESS_OWNER").map_err(|_| "Set UNLESS_OWNER")?)?;

    let options = SqliteConnectOptions::new().filename(db.with_extension("oauth.sqlite3"));
    let app = application(store, host, owner, options).await?;
    let port: u16 = env::var("PORT").unwrap_or_else(|_| "8080".into()).parse()?;
    app.serve(("0.0.0.0", port)).await?;
    Ok(())
}

#[cfg(test)]
mod tests;
