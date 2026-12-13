use crate::{Actor, Edit, Error, Graph, Provenance, Result, Store};
use rusqlite::{OptionalExtension, TransactionBehavior, params};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Transition {
    pub claim: String,
    /// Absent for a claim registered during this batch.
    pub from: Option<String>,
    pub to: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DecisionImpact {
    pub claim: String,
    pub owner: Actor,
    pub from: Option<String>,
    pub to: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Receipt {
    pub before: usize,
    pub revision: usize,
    /// Position after each submitted edit, including no-ops.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub revisions: Vec<usize>,

    pub changed: Vec<Transition>,
    pub grounds_only: Vec<String>,
    /// Decisions on this page, including ones whose standing held.
    pub affected_decisions: Vec<DecisionImpact>,
    pub has_more: bool,
    pub next_after: Option<String>,
}

impl Edit {
    /// Operation name in compact event and review results.
    pub fn operation(&self) -> &'static str {
        match self {
            Edit::Claim { .. } => "claim",
            Edit::Decision { .. } => "decision",
            Edit::Reason { .. } => "reason",
            Edit::Withdraw { .. } => "withdraw",
            Edit::Restore { .. } => "restore",
            Edit::Undercut { .. } => "undercut",
        }
    }

    pub(crate) fn key(&self) -> &str {
        match self {
            Edit::Claim { key, .. } | Edit::Decision { key, .. } | Edit::Reason { key, .. } => key,
            Edit::Withdraw { reason }
            | Edit::Restore { reason }
            | Edit::Undercut { reason, .. } => reason,
        }
    }
}

impl Store {
    /// Commit the whole batch or none of it. Watches retain each intermediate event.
    pub fn apply(&mut self, expected: Option<usize>, edits: &[Edit]) -> Result<Receipt> {
        self.apply_request(expected, edits, None)
    }

    /// The retry record and its edits commit in one transaction. Look up the
    /// request before comparing revisions so a lost response can be recovered.
    pub fn apply_request(
        &mut self,
        expected: Option<usize>,
        edits: &[Edit],
        request_id: Option<&str>,
    ) -> Result<Receipt> {
        self.apply_as(&Actor::local(), expected, edits, request_id)
    }

    pub fn apply_as(
        &mut self,
        actor: &Actor,
        expected: Option<usize>,
        edits: &[Edit],
        request_id: Option<&str>,
    ) -> Result<Receipt> {
        if request_id.is_some_and(|id| id.trim().is_empty() || id.len() > 128) {
            return Err(Error::Invalid(
                "request_id must be nonblank and at most 128 bytes".into(),
            ));
        }
        let mut db = self.db.connection()?;
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let request = request_id
            .map(|id| serde_json::to_string(&(expected, edits)).map(|body| (id, body)))
            .transpose()?;
        if let Some((id, body)) = &request
            && let Some((saved, receipt)) = tx
                .query_row(
                    "SELECT body,receipt FROM requests WHERE workspace=?1 AND author=?2 AND id=?3",
                    params![self.workspace, actor.id, id],
                    |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
                )
                .optional()?
        {
            if saved != *body {
                return Err(Error::RequestConflict);
            }
            return Ok(serde_json::from_str(&receipt)?);
        }
        // Discard the projection on failure. Only committed rows rebuild it.
        let mut graph = std::mem::take(&mut self.graph);
        graph.refresh(&tx, &self.workspace)?;
        let recorded_at: String =
            tx.query_row("SELECT strftime('%Y-%m-%dT%H:%M:%fZ','now')", [], |row| {
                row.get(0)
            })?;
        let origin = Provenance {
            author: actor.clone(),
            recorded_at: Some(recorded_at),
        };
        let receipt = graph.batch(&origin, expected, edits, None)?;
        for (i, entry) in graph.edits_since(receipt.before).iter().enumerate() {
            tx.execute(
                "INSERT INTO edits(workspace,revision,author,author_name,recorded_at,body)
                 VALUES(?1,?2,?3,?4,?5,?6)",
                params![
                    self.workspace,
                    receipt.before + 1 + i,
                    actor.id,
                    actor.name,
                    origin.recorded_at,
                    serde_json::to_string(&entry.edit)?
                ],
            )?;
        }
        if let Some((id, body)) = request {
            tx.execute(
                "INSERT INTO requests(workspace,author,id,body,receipt) VALUES(?1,?2,?3,?4,?5)",
                params![
                    self.workspace,
                    actor.id,
                    id,
                    body,
                    serde_json::to_string(&receipt)?
                ],
            )?;
        }
        tx.commit()?;
        self.graph = graph;
        Ok(receipt)
    }

    /// Build a disposable projection. No SQL writes or reserved request IDs.
    pub fn preview(
        &mut self,
        expected: Option<usize>,
        edits: &[Edit],
        after: Option<&str>,
    ) -> Result<Receipt> {
        self.preview_as(&Actor::local(), expected, edits, after)
    }

    pub fn preview_as(
        &mut self,
        actor: &Actor,
        expected: Option<usize>,
        edits: &[Edit],
        after: Option<&str>,
    ) -> Result<Receipt> {
        let current = self.snapshot()?;
        let mut preview = Graph::default();
        for entry in current.edits_since(0) {
            preview.apply(&entry.edit, &entry.origin)?;
        }
        let origin = Provenance {
            author: actor.clone(),
            recorded_at: None,
        };
        preview.batch(&origin, expected, edits, after)
    }
}
