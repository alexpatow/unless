//! An append-only SQLite log per workspace. The log stores stable
//! application keys. Engine handles never cross a process boundary.
//!
//! ```
//! use unless_sqlite::{Edit, Store};
//! # fn main() -> unless_sqlite::Result<()> {
//! let mut store = Store::open(":memory:")?;
//! let claim = Edit::Claim {
//!     key: "particle".into(),
//!     text: "A new particle near 125–126 GeV".into(),
//! };
//! let receipt = store.apply(Some(0), &[claim])?;
//! let snapshot = store.snapshot()?.explain("particle", Some(receipt.revision))?;
//! assert_eq!(snapshot.claim.standing, "Unsupported");
//! # Ok(())
//! # }
//! ```
mod batch;
mod graph;
pub use batch::{DecisionImpact, Receipt, Transition};
pub use graph::{
    Blocker, Change, Claim, ClaimKind, Decision, Difference, Evidence, Graph, Hit, Match, Reason,
    Review, Snapshot, Trigger,
};

use rusqlite::{Connection, TransactionBehavior};
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Sqlite(#[from] rusqlite::Error),
    #[error(transparent)]
    Engine(#[from] unless::Error),
    #[error("invalid persisted edit: {0}")]
    Json(#[from] serde_json::Error),
    #[error("unknown {0} key: {1}")]
    Unknown(&'static str, String),
    #[error("unknown citation")]
    UnknownCitation,
    #[error("revision {0} does not exist")]
    Revision(usize),
    #[error("expected revision {expected}, found {actual}. Read the graph before retrying")]
    Conflict { expected: usize, actual: usize },
    #[error("{0}")]
    Invalid(String),
    #[error("request_id was already used with different edits or expected_revision")]
    RequestConflict,
    #[error("only the author of {0} can change it")]
    NotAuthor(String),
    #[error("{claim} was created at revision {created}, after revision {requested}")]
    BeforeClaim {
        claim: String,
        created: usize,
        requested: usize,
    },
    #[error("{0}")]
    Definition(String),
    #[error("claim {claim} cannot depend on {premise} because it would create a cycle")]
    Cycle { claim: String, premise: String },
    #[error("edit {index} ({key}): {source}")]
    AtEdit {
        index: usize,
        key: String,
        source: Box<Error>,
    },
    #[error("unsupported or inconsistent Unless database: {0}")]
    InvalidLog(String),
}

/// Supplied by the authenticated host, never deserialized from a tool argument.
/// The immutable ID determines ownership. The name is captured at write time.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Actor {
    pub id: String,
    pub name: String,
}

impl Actor {
    pub fn local() -> Self {
        Self {
            id: "local".into(),
            name: "Local".into(),
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct Provenance {
    pub author: Actor,
    /// UTC commit time. A hypothetical edit has no timestamp.
    pub recorded_at: Option<String>,
}

/// A durable edit. Keys identify a single claim or a single use of a source.
/// Retrying the same definition is safe. Changing it requires a new key.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub enum Edit {
    /// Register a proposition or decision under a stable key.
    Claim { key: String, text: String },
    /// A conclusion owned by the signed-in member. Only they can add reasons to it.
    Decision { key: String, text: String },
    /// Add evidence or a rule. All premises must be supported. Use separate reasons for alternatives.
    Reason {
        key: String,
        /// Key of the claim this reason bears on.
        claim: String,
        side: Side,
        /// Source identifier for direct evidence, or rationale for a rule.
        source: String,
        /// Existing claim keys. Omit for direct evidence.
        #[serde(default)]
        premises: Vec<String>,
    },
    /// Disable a reason by its key.
    Withdraw { reason: String },
    /// Reinstate a withdrawn or undercut reason by its key.
    Restore { reason: String },
    /// Record an accepted objection to one use of a source.
    Undercut {
        reason: String,
        source: String,
        rationale: String,
    },
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum Side {
    For,
    Against,
}

/// One SQLite connection shared by workspace projections within a server.
/// The application authorizes access before handing out a workspace handle.
#[derive(Clone)]
pub struct Database(Arc<Mutex<Connection>>);

impl Database {
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let mut db = Connection::open(path)?;
        db.busy_timeout(Duration::from_secs(5))?;
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let version: i64 = tx.pragma_query_value(None, "user_version", |row| row.get(0))?;
        let app: i64 = tx.pragma_query_value(None, "application_id", |row| row.get(0))?;
        match (app, version) {
            (0, 0)
                if !tx.query_row(
                    "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name NOT GLOB 'sqlite_*')",
                    [],
                    |row| row.get::<_, bool>(0),
                )? =>
            {
                tx.execute_batch(
                    "CREATE TABLE edits(
                    workspace TEXT NOT NULL,
                    revision INTEGER NOT NULL CHECK(revision > 0),
                    author TEXT NOT NULL,
                    author_name TEXT NOT NULL,
                    recorded_at TEXT NOT NULL,
                    body TEXT NOT NULL,
                    PRIMARY KEY(workspace,revision)
                ) STRICT;
                CREATE TABLE requests(
                    workspace TEXT NOT NULL, author TEXT NOT NULL,
                    id TEXT NOT NULL, body TEXT NOT NULL, receipt TEXT NOT NULL,
                    PRIMARY KEY(workspace,author,id)
                ) STRICT;
                PRAGMA application_id=0x554E4C53;
                PRAGMA user_version=2;",
                )?;
            }
            (0x554E4C53, 2) => {}
            (0x554E4C53, 1) => {
                return Err(Error::InvalidLog(
                    "single-user database. Point UNLESS_DB at a fresh file for workspaces".into(),
                ));
            }
            _ => {
                return Err(Error::InvalidLog(format!(
                    "application {app}, version {version}"
                )));
            }
        }
        tx.commit()?;
        Ok(Self(Arc::new(Mutex::new(db))))
    }

    fn connection(&self) -> Result<MutexGuard<'_, Connection>> {
        self.0
            .lock()
            .map_err(|_| Error::InvalidLog("database unavailable".into()))
    }

    /// Data is loaded on first use, without opening a connection per member.
    pub fn workspace(&self, workspace: &str) -> Result<Store> {
        if workspace.trim().is_empty() {
            return Err(Error::Invalid("workspace cannot be empty".into()));
        }
        Ok(Store {
            db: self.clone(),
            workspace: workspace.into(),
            graph: Graph::default(),
        })
    }
}

/// A projection bound to one workspace for its lifetime. Concurrent connections
/// observe committed edits on the next read or write.
pub struct Store {
    db: Database,
    workspace: String,
    graph: Graph,
}

impl Store {
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        Self::open_workspace(path, "personal:local")
    }

    pub fn open_workspace(path: impl AsRef<Path>, workspace: &str) -> Result<Self> {
        let mut store = Database::open(path)?.workspace(workspace)?;
        store.snapshot()?;
        Ok(store)
    }

    /// Read the committed cursor without rebuilding the workspace in memory.
    pub fn latest_revision(&self) -> Result<usize> {
        let db = self.db.connection()?;
        let mut stmt =
            db.prepare_cached("SELECT COALESCE(MAX(revision), 0) FROM edits WHERE workspace = ?1")?;
        Ok(stmt.query_row([&self.workspace], |row| row.get(0))?)
    }

    /// Refresh the in-memory projection and borrow a consistent revision.
    pub fn snapshot(&mut self) -> Result<&Graph> {
        let db = self.db.connection()?;
        if let Err(error) = self.graph.refresh(&db, &self.workspace) {
            self.graph = Graph::default();
            return Err(error);
        }
        Ok(&self.graph)
    }
}
