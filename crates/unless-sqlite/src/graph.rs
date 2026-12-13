use crate::{Edit, Error, Result, Side};
use rusqlite::Connection;
use serde::Serialize;
use std::collections::{BTreeMap, HashMap};
use unless::{ClaimId, Engine, Explanation, Ground, ReasonId, Revision};

#[derive(Debug, Serialize)]
pub struct Claim {
    pub key: String,
    pub text: String,
    pub standing: String,
}

#[derive(Debug, Serialize)]
pub struct Evidence {
    pub key: String,
    pub claim: String,
    pub source: String,
    pub side: Side,
    pub premises: Vec<String>,
}

/// A registered reason can be enabled but blocked by an unmet premise.
#[derive(Debug, Serialize)]
pub struct Reason {
    #[serde(flatten)]
    pub evidence: Evidence,
    pub enabled: bool,
    pub blocked_by: Vec<String>,
    pub last_edit: Edit,
}

#[derive(Debug, Serialize)]
pub struct Snapshot {
    pub revision: usize,
    #[serde(flatten)]
    pub claim: Claim,
    pub grounds: Vec<Evidence>,
    pub upstream: Vec<Evidence>,
}

#[derive(Debug, Serialize)]
pub struct Change {
    pub edit: Edit,
    pub reason: String,
    pub path: Vec<String>,
    pub standing_changed: bool,
    pub grounds_changed: bool,
    pub before: Snapshot,
    pub after: Snapshot,
}

#[derive(Default)]
pub struct Graph {
    engine: Engine,
    claims: BTreeMap<String, ClaimId>,
    claim_keys: HashMap<ClaimId, String>,
    reasons: HashMap<String, ReasonId>,
    reason_keys: HashMap<ReasonId, String>,
    last_edit: HashMap<ReasonId, usize>,
    edits: Vec<Edit>,
    revisions: Vec<Revision>,
    numbers: HashMap<Revision, usize>,
}

fn required(field: &str, value: &str) -> Result<()> {
    if value.trim().is_empty() {
        return Err(Error::Invalid(format!("{field} cannot be blank")));
    }
    Ok(())
}

impl Graph {
    pub fn revision(&self) -> usize {
        self.edits.len()
    }

    pub(crate) fn refresh(&mut self, db: &Connection) -> Result<()> {
        let mut stmt = db.prepare_cached(
            "SELECT revision,body FROM edits WHERE revision > ?1 ORDER BY revision",
        )?;
        let mut rows = stmt.query([self.revision()])?;
        while let Some(row) = rows.next()? {
            let n: usize = row.get(0)?;
            let edit: Edit = serde_json::from_str(&row.get::<_, String>(1)?)?;
            if n != self.revision() + 1 || !self.apply(&edit)? {
                return Err(Error::InvalidLog(format!(
                    "unexpected edit at revision {n}"
                )));
            }
        }
        Ok(())
    }

    fn claim(&self, key: &str) -> Result<ClaimId> {
        self.claims
            .get(key)
            .copied()
            .ok_or_else(|| Error::Unknown("claim", key.into()))
    }

    fn reason(&self, key: &str) -> Result<ReasonId> {
        self.reasons
            .get(key)
            .copied()
            .ok_or_else(|| Error::Unknown("reason", key.into()))
    }

    fn position(&self, n: usize) -> Result<Revision> {
        if n == 0 {
            return Err(unless::Error::BeforeClaim.into());
        }
        self.revisions.get(n - 1).copied().ok_or(Error::Revision(n))
    }

    pub(crate) fn apply(&mut self, edit: &Edit) -> Result<bool> {
        let previous = self.engine.revision();
        let reason = match edit {
            Edit::Claim { key, text } => {
                required("claim key", key)?;
                required("claim text", text)?;
                if let Some(id) = self.claims.get(key) {
                    if self.engine.claim_text(*id)? == text {
                        return Ok(false);
                    }
                    return Err(Error::Invalid(format!(
                        "claim key {key} has different text"
                    )));
                }
                let id = self.engine.claim(text);
                self.claims.insert(key.clone(), id);
                self.claim_keys.insert(id, key.clone());
                None
            }
            Edit::Reason {
                key,
                claim,
                side,
                source,
                premises,
            } => {
                required("reason key", key)?;
                required("source", source)?;
                let target = self.claim(claim)?;
                let ids = premises
                    .iter()
                    .map(|k| self.claim(k))
                    .collect::<Result<Vec<_>>>()?;
                let id = match side {
                    Side::For => self.engine.support_if(target, source, &ids)?,
                    Side::Against => self.engine.oppose_if(target, source, &ids)?,
                };
                if self
                    .reasons
                    .get(key)
                    .is_some_and(|existing| *existing != id)
                {
                    return Err(Error::Invalid(format!(
                        "reason key {key} has a different definition"
                    )));
                }
                if let Some(existing) = self.reason_keys.get(&id)
                    && existing != key
                {
                    return Err(Error::Invalid(format!(
                        "reason already registered as {existing}"
                    )));
                }
                self.reasons.insert(key.clone(), id);
                self.reason_keys.insert(id, key.clone());
                Some(id)
            }
            Edit::Withdraw { reason } => {
                let id = self.reason(reason)?;
                self.engine.withdraw(id)?;
                Some(id)
            }
            Edit::Restore { reason } => {
                let id = self.reason(reason)?;
                self.engine.restore(id)?;
                Some(id)
            }
            Edit::Undercut {
                reason,
                source,
                rationale,
            } => {
                required("objection source", source)?;
                required("rationale", rationale)?;
                let id = self.reason(reason)?;
                self.engine.undercut(id, source, rationale)?;
                Some(id)
            }
        };
        let revision = self.engine.revision();
        if revision == previous {
            return Ok(false);
        }
        if let Some(id) = reason {
            self.last_edit.insert(id, self.revision());
        }
        self.edits.push(edit.clone());
        self.revisions.push(revision);
        self.numbers.insert(revision, self.revision());
        Ok(true)
    }

    fn evidence(&self, g: &Ground) -> Evidence {
        Evidence {
            key: self.reason_keys[&g.id].clone(),
            claim: self.claim_keys[&g.id.claim()].clone(),
            source: g.source.clone(),
            side: match g.side {
                unless::Side::For => Side::For,
                unless::Side::Against => Side::Against,
            },
            premises: g
                .premises
                .iter()
                .map(|id| self.claim_keys[id].clone())
                .collect(),
        }
    }

    fn describe(&self, e: &Explanation) -> Result<Claim> {
        Ok(Claim {
            key: self.claim_keys[&e.claim].clone(),
            text: self.engine.claim_text(e.claim)?.to_owned(),
            standing: format!("{:?}", e.standing),
        })
    }

    fn project(&self, e: Explanation) -> Result<Snapshot> {
        Ok(Snapshot {
            revision: self.numbers[&e.revision],
            claim: self.describe(&e)?,
            grounds: e.grounds.iter().map(|g| self.evidence(g)).collect(),
            upstream: e.upstream.iter().map(|g| self.evidence(g)).collect(),
        })
    }

    /// Search claim text, keys and active evidence. A claim's creation
    /// revision identifies it without putting private text in a citation URL.
    pub fn search(&self, query: &str, limit: usize) -> Result<Vec<(usize, String)>> {
        let terms: Vec<_> = query.split_whitespace().map(str::to_lowercase).collect();
        if terms.is_empty() {
            return Err(Error::Invalid("supply a search query".into()));
        }
        let mut results = Vec::new();
        for (index, edit) in self.edits.iter().enumerate() {
            if results.len() == limit {
                break;
            }
            let Edit::Claim { key, text } = edit else {
                continue;
            };
            let view = self.engine.explain(self.claim(key)?)?;
            let mut document = format!("{key} {text}");
            for ground in view.grounds.iter().chain(&view.upstream) {
                document.push(' ');
                document.push_str(&ground.source);
            }
            let document = document.to_lowercase();
            if terms.iter().all(|term| document.contains(term)) {
                results.push((index + 1, text.clone()));
            }
        }
        Ok(results)
    }

    /// Resolve a search result at the exact revision the caller saw.
    pub fn citation(&self, created: usize, revision: usize) -> Result<Snapshot> {
        match created.checked_sub(1).and_then(|i| self.edits.get(i)) {
            Some(Edit::Claim { key, .. }) => self.explain(key, Some(revision)),
            _ => Err(Error::Invalid("unknown citation".into())),
        }
    }

    /// List matching claims in stable key order, starting strictly after a key.
    pub fn list(&self, query: &str, after: Option<&str>, limit: usize) -> Result<Vec<Claim>> {
        let query = query.to_lowercase();
        let mut items = Vec::new();
        for (key, id) in &self.claims {
            if items.len() == limit {
                break;
            }
            if after.is_some_and(|cursor| key.as_str() <= cursor) {
                continue;
            }
            if key.to_lowercase().contains(&query)
                || self.engine.claim_text(*id)?.to_lowercase().contains(&query)
            {
                items.push(self.describe(&self.engine.explain(*id)?)?);
            }
        }
        Ok(items)
    }

    pub fn explain(&self, key: &str, revision: Option<usize>) -> Result<Snapshot> {
        let id = self.claim(key)?;
        let revision = revision
            .map(|n| self.position(n))
            .transpose()?
            .unwrap_or(self.engine.revision());
        self.project(self.engine.explain_at(id, revision)?)
    }

    /// Current direct reasons, including withdrawn and blocked ones.
    pub fn reasons(&self, key: &str) -> Result<Vec<Reason>> {
        let claim = self.claim(key)?;
        let mut results = Vec::new();
        for id in self.reasons.values().filter(|id| id.claim() == claim) {
            let reason = self.engine.reason(*id)?;
            let last_edit = self.edits[self.last_edit[id]].clone();
            let mut blocked_by = Vec::new();
            for premise in &reason.premises {
                if self.engine.explain(*premise)?.standing != unless::Standing::Supported {
                    blocked_by.push(self.claim_keys[premise].clone());
                }
            }
            results.push(Reason {
                evidence: self.evidence(reason),
                enabled: matches!(last_edit, Edit::Reason { .. } | Edit::Restore { .. }),
                blocked_by,
                last_edit,
            });
        }
        results.sort_by(|a, b| a.evidence.key.cmp(&b.evidence.key));
        Ok(results)
    }

    pub fn what_if_withdraw(&self, key: &str, reasons: &[String]) -> Result<Snapshot> {
        let ids = reasons
            .iter()
            .map(|k| self.reason(k))
            .collect::<Result<Vec<_>>>()?;
        self.project(self.engine.what_if_withdraw(self.claim(key)?, &ids)?)
    }

    pub fn critical_evidence(&self, key: &str) -> Result<Vec<Evidence>> {
        self.engine
            .critical_evidence(self.claim(key)?)?
            .into_iter()
            .map(|id| Ok(self.evidence(self.engine.reason(id)?)))
            .collect()
    }

    pub fn dependents(&self, key: &str) -> Result<Vec<Claim>> {
        self.engine
            .dependents(self.claim(key)?)?
            .into_iter()
            .map(|id| self.describe(&self.engine.explain(id)?))
            .collect()
    }

    /// Follow the engine's watch after a durable revision, including changes
    /// to upstream grounds that leave the conclusion's standing unchanged.
    pub fn changes_since(&self, key: &str, after: usize, limit: usize) -> Result<Vec<Change>> {
        let mut watch = self.engine.watch(self.claim(key)?, self.position(after)?)?;
        let mut changes = Vec::new();
        while changes.len() < limit {
            let Some(change) = self.engine.poll(&mut watch) else {
                break;
            };
            let revision = self.numbers[&change.after.revision];
            changes.push(Change {
                edit: self.edits[revision - 1].clone(),
                reason: self.reason_keys[&change.reason].clone(),
                path: change
                    .path
                    .iter()
                    .map(|id| self.claim_keys[id].clone())
                    .collect(),
                standing_changed: change.standing_changed(),
                grounds_changed: change.grounds_changed(),
                before: self.project(change.before)?,
                after: self.project(change.after)?,
            });
        }
        Ok(changes)
    }
}
