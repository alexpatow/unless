//! Both transports bind the same tool router to one authenticated member.
mod access;
mod app;
mod auth;
mod citations;
mod routes;
mod tools;

use access::{Directory, Member};
use rmcp::{ServiceExt, transport::stdio};
use std::path::PathBuf;
use tools::Server;

type Setup<T> = Result<T, Box<dyn std::error::Error>>;

#[tokio::main(worker_threads = 2)]
async fn main() -> Setup<()> {
    let path =
        PathBuf::from(std::env::var_os("UNLESS_DB").unwrap_or_else(|| "unless.sqlite3".into()));
    let member = match std::env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [] if std::env::var_os("UNLESS_ACCESS").is_none() => {
            let db = unless_sqlite::Database::open(&path)?;
            Member::private(&db, unless_sqlite::Actor::local())?.into()
        }
        // Trusted local launch only. HTTP never accepts a caller-selected identity.
        [mode, id] if mode == "--member" => {
            Directory::load(&path)?.get(id).ok_or("Unknown member")?
        }
        [mode] if mode == "http" => return app::serve(&path).await,
        _ => return Err("Usage: unless-mcp [http | --member <provider:id>]".into()),
    };
    Server::new(member, None)
        .serve(stdio())
        .await?
        .waiting()
        .await?;
    Ok(())
}
