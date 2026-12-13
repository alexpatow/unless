//! Both transports share one tool router and one SQLite graph.
mod app;
mod auth;
mod citations;
mod routes;
mod tools;

use rmcp::{ServiceExt, transport::stdio};
use tools::Server;
use unless_sqlite::Store;

type Setup<T> = Result<T, Box<dyn std::error::Error>>;

#[tokio::main(worker_threads = 2)]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::var_os("UNLESS_DB").unwrap_or_else(|| "unless.sqlite3".into());
    let store = Store::open(&path)?;
    match std::env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [] => {
            Server::new(store, None)
                .serve(stdio())
                .await?
                .waiting()
                .await?;
        }
        [mode] if mode == "http" => app::serve(store, std::path::Path::new(&path)).await?,
        _ => return Err("Usage: unless-mcp [http]".into()),
    }
    Ok(())
}
