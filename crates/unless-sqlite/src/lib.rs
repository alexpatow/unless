//! An append-only SQLite log for one Unless graph. The log stores stable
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
mod graph;
pub use graph::{Change, Claim, Evidence, Graph, Reason, Snapshot};

use rusqlite::{Connection, TransactionBehavior};
use serde::{Deserialize, Serialize};
use std::path::Path;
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
    #[error("revision {0} does not exist")]
    Revision(usize),
    #[error("expected revision {expected}, found {actual}. Read the graph before retrying")]
    Conflict { expected: usize, actual: usize },
    #[error("{0}")]
    Invalid(String),
    #[error("unsupported or inconsistent Unless database: {0}")]
    InvalidLog(String),
}

/// A durable edit. Keys identify a single claim or a single use of a source.
/// Retrying the same definition is safe. Changing it requires a new key.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub enum Edit {
    /// Register a proposition or decision under a stable key.
    Claim { key: String, text: String },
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

#[derive(Debug, Serialize)]
pub struct Receipt {
    pub before: usize,
    pub revision: usize,
    /// Position after each submitted edit, including no-ops.
    pub revisions: Vec<usize>,
}

/// One connection and its cached projection. Concurrent connections see
/// committed edits on their next read or write.
pub struct Store {
    db: Connection,
    graph: Graph,
}

impl Store {
    /// Open an existing log or initialize an empty database.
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
                    revision INTEGER PRIMARY KEY CHECK(revision > 0),
                    body TEXT NOT NULL
                ) STRICT;
                PRAGMA application_id=0x554E4C53;
                PRAGMA user_version=1;",
                )?;
            }
            (0x554E4C53, 1) => {}
            _ => {
                return Err(Error::InvalidLog(format!(
                    "application {app}, version {version}"
                )));
            }
        }
        tx.commit()?;
        let mut store = Self {
            db,
            graph: Graph::default(),
        };
        store.snapshot()?;
        Ok(store)
    }

    /// Refresh the in-memory projection and borrow a consistent revision.
    pub fn snapshot(&mut self) -> Result<&Graph> {
        if let Err(error) = self.graph.refresh(&self.db) {
            self.graph = Graph::default();
            return Err(error);
        }
        Ok(&self.graph)
    }

    /// Commit the whole batch or none of it. A watch can still inspect each
    /// individual edit after commit. Supply a revision to reject stale writes.
    pub fn apply(&mut self, expected_revision: Option<usize>, edits: &[Edit]) -> Result<Receipt> {
        if edits.is_empty() {
            return Err(Error::Invalid("supply at least one edit".into()));
        }
        let tx = self
            .db
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        // Leave an empty cache on any failure, including a failed commit.
        // The next operation reconstructs it solely from committed rows.
        let mut graph = std::mem::take(&mut self.graph);
        graph.refresh(&tx)?;
        let before = graph.revision();
        if let Some(expected) = expected_revision
            && expected != before
        {
            self.graph = graph;
            return Err(Error::Conflict {
                expected,
                actual: before,
            });
        }
        let mut revisions = Vec::with_capacity(edits.len());
        for edit in edits {
            if graph.apply(edit)? {
                tx.execute(
                    "INSERT INTO edits(revision,body) VALUES(?1,?2)",
                    rusqlite::params![graph.revision(), serde_json::to_string(edit)?],
                )?;
            }
            revisions.push(graph.revision());
        }
        tx.commit()?;
        let revision = graph.revision();
        self.graph = graph;
        Ok(Receipt {
            before,
            revision,
            revisions,
        })
    }
}
