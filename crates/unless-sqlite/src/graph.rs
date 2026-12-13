mod discovery;
mod impact;
mod review;
pub use discovery::{Hit, Match};
pub use impact::Difference;
pub use review::{Blocker, Decision, Review, Trigger};

use crate::{Actor, Edit, Error, Provenance, Result, Side};
use rusqlite::Connection;
use serde::Serialize;
use std::collections::{BTreeMap, HashMap};
use unless::{ClaimId, Engine, Explanation, Ground, ReasonId, Revision};

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ClaimKind {
    Claim,
    Decision,
}

pub(crate) struct Entry {
    pub edit: Edit,
    pub origin: Provenance,
}

#[derive(Debug, Serialize)]
pub struct Claim {
    pub key: String,
    pub text: String,
    pub standing: String,
    pub created_revision: usize,
    pub kind: ClaimKind,
    #[serde(flatten)]
    pub origin: Provenance,
}

#[derive(Debug, Serialize)]
pub struct Evidence {
    pub key: String,
    pub claim: String,
    pub source: String,
    pub side: Side,
    pub premises: Vec<String>,
    pub created_revision: usize,
    #[serde(flatten)]
    pub origin: Provenance,
}

fn is_definition(edit: &Edit) -> bool {
    matches!(edit, Edit::Reason { .. })
}

/// A registered reason can be enabled but blocked by an unmet premise.
#[derive(Debug, Serialize)]
pub struct Reason {
    #[serde(flatten)]
    pub evidence: Evidence,
    pub enabled: bool,
    pub blocked_by: Vec<String>,
    #[serde(skip_serializing_if = "is_definition")]
    pub last_edit: Edit,
    pub last_edit_revision: usize,
    pub last_edit_origin: Provenance,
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
    pub origin: Provenance,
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
    history: HashMap<ReasonId, Vec<usize>>,
    created: HashMap<ClaimId, usize>,
    edits: Vec<Entry>,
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

    /// The wording of an existing proposition, including a member's decision.
    pub fn claim_text(&self, key: &str) -> Option<&str> {
        let id = self.claims.get(key)?;
        Some(self.engine.claim_text(*id).expect("registered claim"))
    }

    pub(crate) fn refresh(&mut self, db: &Connection, workspace: &str) -> Result<()> {
        let mut stmt = db.prepare_cached(
            "SELECT revision,body,author,author_name,recorded_at FROM edits
             WHERE workspace=?1 AND revision > ?2 ORDER BY revision",
        )?;
        let mut rows = stmt.query(rusqlite::params![workspace, self.revision()])?;
        while let Some(row) = rows.next()? {
            let n: usize = row.get(0)?;
            let edit: Edit = serde_json::from_str(&row.get::<_, String>(1)?)?;
            let origin = Provenance {
                author: Actor {
                    id: row.get(2)?,
                    name: row.get(3)?,
                },
                recorded_at: Some(row.get(4)?),
            };
            if n != self.revision() + 1 || !self.apply(&edit, &origin)? {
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

    fn at(&self, id: ClaimId, n: usize) -> Result<Revision> {
        let created = self.created[&id];
        if n < created {
            return Err(Error::BeforeClaim {
                claim: self.claim_keys[&id].clone(),
                created,
                requested: n,
            });
        }
        self.position(n)
    }

    fn position(&self, n: usize) -> Result<Revision> {
        if n == 0 {
            return Err(unless::Error::BeforeClaim.into());
        }
        self.revisions.get(n - 1).copied().ok_or(Error::Revision(n))
    }

    fn definition(&self, id: ClaimId) -> &Entry {
        &self.edits[self.created[&id] - 1]
    }

    fn decision_owner(&self, id: ClaimId) -> Option<&Actor> {
        let entry = self.definition(id);
        matches!(entry.edit, Edit::Decision { .. }).then_some(&entry.origin.author)
    }

    fn owned_reason(&self, key: &str, actor: &Actor) -> Result<ReasonId> {
        let id = self.reason(key)?;
        let author = &self.edits[self.history[&id][0]].origin.author;
        if author.id != actor.id {
            return Err(Error::NotAuthor(key.into()));
        }
        Ok(id)
    }

    pub(crate) fn apply(&mut self, edit: &Edit, origin: &Provenance) -> Result<bool> {
        let previous = self.engine.revision();
        let reason = match edit {
            Edit::Claim { key, text } | Edit::Decision { key, text } => {
                required("claim key", key)?;
                required("claim text", text)?;
                if let Some(id) = self.claims.get(key) {
                    if self.engine.claim_text(*id)? == text
                        && self.decision_owner(*id).is_some()
                            == matches!(edit, Edit::Decision { .. })
                    {
                        if self
                            .decision_owner(*id)
                            .is_some_and(|owner| owner.id != origin.author.id)
                        {
                            return Err(Error::NotAuthor(key.clone()));
                        }
                        return Ok(false);
                    }
                    return Err(Error::Definition(format!(
                        "claim key {key} has different text or kind"
                    )));
                }
                let id = self.engine.claim(text);
                self.claims.insert(key.clone(), id);
                self.claim_keys.insert(id, key.clone());
                self.created.insert(id, self.revision() + 1);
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
                if self
                    .decision_owner(target)
                    .is_some_and(|owner| owner.id != origin.author.id)
                {
                    return Err(Error::NotAuthor(claim.clone()));
                }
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
                    return Err(Error::Definition(format!(
                        "reason key {key} has a different definition"
                    )));
                }
                if let Some(existing) = self.reason_keys.get(&id)
                    && existing != key
                {
                    return Err(Error::Definition(format!(
                        "reason already registered as {existing}"
                    )));
                }
                self.reasons.insert(key.clone(), id);
                self.reason_keys.insert(id, key.clone());
                Some(id)
            }
            Edit::Withdraw { reason } => {
                let id = self.owned_reason(reason, &origin.author)?;
                self.engine.withdraw(id)?;
                Some(id)
            }
            Edit::Restore { reason } => {
                let id = self.owned_reason(reason, &origin.author)?;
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
                let id = self.owned_reason(reason, &origin.author)?;
                self.engine.undercut(id, source, rationale)?;
                Some(id)
            }
        };
        let revision = self.engine.revision();
        if revision == previous {
            return Ok(false);
        }
        if let Some(id) = reason {
            let index = self.revision();
            self.history.entry(id).or_default().push(index);
        }
        self.edits.push(Entry {
            edit: edit.clone(),
            origin: origin.clone(),
        });
        self.revisions.push(revision);
        self.numbers.insert(revision, self.revision());
        Ok(true)
    }

    fn evidence(&self, g: &Ground) -> Evidence {
        let index = self.history[&g.id][0];
        Evidence {
            created_revision: index + 1,
            origin: self.edits[index].origin.clone(),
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
            created_revision: self.created[&e.claim],
            kind: if self.decision_owner(e.claim).is_some() {
                ClaimKind::Decision
            } else {
                ClaimKind::Claim
            },
            origin: self.definition(e.claim).origin.clone(),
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

    /// Resolve a search result at the exact revision the caller saw.
    pub fn citation(&self, created: usize, revision: usize) -> Result<Snapshot> {
        match created
            .checked_sub(1)
            .and_then(|i| self.edits.get(i))
            .map(|entry| &entry.edit)
        {
            Some(Edit::Claim { key, .. } | Edit::Decision { key, .. }) => {
                self.explain(key, Some(revision))
            }
            _ => Err(Error::UnknownCitation),
        }
    }

    pub fn explain(&self, key: &str, revision: Option<usize>) -> Result<Snapshot> {
        let id = self.claim(key)?;
        let revision = self.at(id, revision.unwrap_or(self.revision()))?;
        self.project(self.engine.explain_at(id, revision)?)
    }

    /// Current direct reasons, including withdrawn and blocked ones.
    pub fn reasons(&self, key: &str) -> Result<Vec<Reason>> {
        self.reasons_at(key, self.revision())
    }

    fn reasons_at(&self, key: &str, revision: usize) -> Result<Vec<Reason>> {
        let claim = self.claim(key)?;
        let position = self.at(claim, revision)?;
        let mut results = Vec::new();
        for id in self.reasons.values().filter(|id| id.claim() == claim) {
            let reason = self.engine.reason(*id)?;
            let history = &self.history[id];
            let end = history.partition_point(|&i| i < revision);
            if end == 0 {
                continue;
            }
            let last = history[end - 1];
            let last_edit = self.edits[last].edit.clone();
            let mut blocked_by = Vec::new();
            for premise in &reason.premises {
                if self.engine.explain_at(*premise, position)?.standing
                    != unless::Standing::Supported
                {
                    blocked_by.push(self.claim_keys[premise].clone());
                }
            }
            results.push(Reason {
                evidence: self.evidence(reason),
                enabled: matches!(last_edit, Edit::Reason { .. } | Edit::Restore { .. }),
                blocked_by,
                last_edit,
                last_edit_revision: last + 1,
                last_edit_origin: self.edits[last].origin.clone(),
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
        self.critical_at(key, self.revision())
    }

    pub fn critical_at(&self, key: &str, revision: usize) -> Result<Vec<Evidence>> {
        let claim = self.claim(key)?;
        self.engine
            .critical_evidence_at(claim, self.at(claim, revision)?)?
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
        let claim = self.claim(key)?;
        let mut watch = self.engine.watch(claim, self.at(claim, after)?)?;
        let mut changes = Vec::new();
        while changes.len() < limit {
            let Some(change) = self.engine.poll(&mut watch) else {
                break;
            };
            let revision = self.numbers[&change.after.revision];
            changes.push(Change {
                edit: self.edits[revision - 1].edit.clone(),
                origin: self.edits[revision - 1].origin.clone(),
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
