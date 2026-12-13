use super::{Edit, Entry, Error, Graph, Result, Snapshot};
use crate::{DecisionImpact, Provenance, Receipt, Transition};
use serde::Serialize;
use std::collections::BTreeSet;

#[derive(Serialize)]
pub struct Difference<'a> {
    pub standing_changed: bool,
    pub grounds_changed: bool,
    pub lost: Vec<&'a str>,
    pub gained: Vec<&'a str>,
}

impl Snapshot {
    fn keys(&self) -> BTreeSet<&str> {
        self.grounds
            .iter()
            .chain(&self.upstream)
            .map(|g| g.key.as_str())
            .collect()
    }
    pub fn difference<'a>(&'a self, after: &'a Snapshot) -> Difference<'a> {
        let old = self.keys();
        let new = after.keys();
        Difference {
            standing_changed: self.claim.standing != after.claim.standing,
            grounds_changed: old != new,
            lost: old.difference(&new).copied().collect(),
            gained: new.difference(&old).copied().collect(),
        }
    }
}

impl Graph {
    pub(crate) fn edits_since(&self, start: usize) -> &[Entry] {
        &self.edits[start..]
    }

    pub(crate) fn batch(
        &mut self,
        origin: &Provenance,
        expected: Option<usize>,
        edits: &[Edit],
        after: Option<&str>,
    ) -> Result<Receipt> {
        if edits.is_empty() {
            return Err(Error::Invalid("supply at least one edit".into()));
        }
        let before = self.revision();
        if let Some(expected) = expected
            && expected != before
        {
            return Err(Error::Conflict {
                expected,
                actual: before,
            });
        }
        let mut revisions = Vec::with_capacity(edits.len());
        for (index, edit) in edits.iter().enumerate() {
            if let Err(error) = self.apply(edit, origin) {
                let source = match error {
                    Error::Engine(unless::Error::Cycle {
                        conclusion,
                        premise,
                    }) => Error::Cycle {
                        claim: self.claim_keys[&conclusion].clone(),
                        premise: self.claim_keys[&premise].clone(),
                    },
                    other => other,
                };
                return Err(Error::AtEdit {
                    index,
                    key: edit.key().into(),
                    source: Box::new(source),
                });
            }
            revisions.push(self.revision());
        }
        let mut receipt = self.impact(before, self.revision(), after)?;
        receipt.revisions = revisions;
        Ok(receipt)
    }

    /// Net effect between two fixed positions, even if later writes have arrived.
    pub fn impact(&self, before: usize, revision: usize, after: Option<&str>) -> Result<Receipt> {
        if revision > self.revision() {
            return Err(Error::Revision(revision));
        }
        if before > revision {
            return Err(Error::Invalid("before must not exceed revision".into()));
        }
        let mut roots = BTreeSet::new();
        for entry in &self.edits[before..revision] {
            let edit = &entry.edit;
            let claim = match edit {
                Edit::Claim { key, .. }
                | Edit::Decision { key, .. }
                | Edit::Reason { claim: key, .. } => self.claim(key)?,
                _ => self.reason(edit.key())?.claim(),
            };
            roots.insert(&self.claim_keys[&claim]);
        }
        let mut candidates = roots.clone();
        for key in roots {
            for id in self.engine.dependents(self.claim(key)?)? {
                if self.created[&id] <= revision {
                    candidates.insert(&self.claim_keys[&id]);
                }
            }
        }
        let mut changed = Vec::new();
        let mut grounds_only = Vec::new();
        let mut affected_decisions = Vec::new();
        let mut last = None;
        let mut has_more = false;
        for key in candidates {
            if after.is_some_and(|cursor| key.as_str() <= cursor) {
                continue;
            }
            let claim = self.claim(key)?;
            let previous = if self.created[&claim] > before {
                None
            } else {
                Some(self.explain(key, Some(before))?)
            };
            let current = self.explain(key, Some(revision))?;
            let standing = previous
                .as_ref()
                .is_none_or(|old| old.claim.standing != current.claim.standing);
            if !standing
                && previous
                    .as_ref()
                    .is_some_and(|old| old.keys() == current.keys())
            {
                continue;
            }
            if changed.len() + grounds_only.len() == 50 {
                has_more = true;
                break;
            }
            last = Some(key.clone());
            if let Some(owner) = self.decision_owner(claim) {
                affected_decisions.push(DecisionImpact {
                    claim: key.clone(),
                    owner: owner.clone(),
                    from: previous.as_ref().map(|old| old.claim.standing.clone()),
                    to: current.claim.standing.clone(),
                });
            }
            if standing {
                changed.push(Transition {
                    claim: key.clone(),
                    from: previous.map(|old| old.claim.standing),
                    to: current.claim.standing,
                });
            } else {
                grounds_only.push(key.clone());
            }
        }
        Ok(Receipt {
            before,
            revision,
            revisions: Vec::new(),
            changed,
            grounds_only,
            affected_decisions,
            has_more,
            next_after: last.filter(|_| has_more),
        })
    }

    pub fn inactive(&self, keys: &[String]) -> Result<Vec<String>> {
        let mut inactive = BTreeSet::new();
        for key in keys {
            let id = self.reason(key)?;
            if matches!(
                self.edits[*self.history[&id].last().expect("registered reason")].edit,
                Edit::Undercut { .. } | Edit::Withdraw { .. }
            ) {
                inactive.insert(key.clone());
            }
        }
        Ok(inactive.into_iter().collect())
    }
}
