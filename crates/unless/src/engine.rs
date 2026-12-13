mod evaluation;

use std::collections::{HashSet, VecDeque};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::{Cause, Change, ClaimId, Error, Explanation, Ground, ReasonId, Revision, Side, Watch};

/// An in-memory history shared by all claims in one application.
pub struct Engine {
    revision: Revision,
    claims: Vec<Claim>,
}

struct Claim {
    text: String,
    created: Revision,
    reasons: Vec<Reason>,
    dependents: Vec<ClaimId>,
    // Candidate changes include writes behind inactive arguments. Poll checks
    // the actual explanations before returning an event.
    changes: Vec<Arc<Update>>,
}

struct Reason {
    ground: Ground,
    history: Vec<Arc<Update>>,
}

struct Update {
    reason: ReasonId,
    revision: Revision,
    cause: Cause,
}

impl Reason {
    fn position_after(&self, revision: Revision) -> usize {
        self.history
            .partition_point(|u| u.revision.number <= revision.number)
    }

    fn active_at(&self, revision: Revision) -> bool {
        self.history[..self.position_after(revision)]
            .last()
            .is_some_and(|update| update.cause.active())
    }
}

impl Default for Engine {
    fn default() -> Self {
        Self::new()
    }
}

impl Engine {
    pub fn new() -> Self {
        static NEXT_ENGINE: AtomicUsize = AtomicUsize::new(0);
        let engine = NEXT_ENGINE
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_add(1))
            .expect("exhausted engine IDs");
        Self {
            revision: Revision { engine, number: 0 },
            claims: Vec::new(),
        }
    }

    /// Snapshot the position shared by all claims and watches.
    pub fn revision(&self) -> Revision {
        self.revision
    }

    /// Register a distinct proposition, even if its wording matches another.
    pub fn claim(&mut self, text: impl Into<String>) -> ClaimId {
        let id = ClaimId {
            engine: self.revision.engine,
            index: self.claims.len(),
        };
        self.revision.number += 1;
        self.claims.push(Claim {
            text: text.into(),
            created: self.revision,
            reasons: Vec::new(),
            dependents: Vec::new(),
            changes: Vec::new(),
        });
        id
    }

    pub fn claim_text(&self, id: ClaimId) -> Result<&str, Error> {
        Ok(&self.get_claim(id)?.text)
    }

    fn get_claim(&self, id: ClaimId) -> Result<&Claim, Error> {
        if id.engine != self.revision.engine {
            return Err(Error::WrongEngine);
        }
        Ok(&self.claims[id.index])
    }

    /// Repeating a source on the same side returns its original ID, even after withdrawal.
    pub fn support(
        &mut self,
        claim: ClaimId,
        source: impl Into<String>,
    ) -> Result<ReasonId, Error> {
        self.add_reason(claim, Side::For, source.into(), &[])
    }

    pub fn oppose(&mut self, claim: ClaimId, source: impl Into<String>) -> Result<ReasonId, Error> {
        self.add_reason(claim, Side::Against, source.into(), &[])
    }

    /// Support a conclusion while every premise is `Supported`.
    /// Repeating the same rationale and premise set returns the same reason.
    pub fn support_if(
        &mut self,
        claim: ClaimId,
        rationale: impl Into<String>,
        premises: &[ClaimId],
    ) -> Result<ReasonId, Error> {
        self.add_reason(claim, Side::For, rationale.into(), premises)
    }

    /// Oppose a conclusion while every premise is `Supported`.
    pub fn oppose_if(
        &mut self,
        claim: ClaimId,
        rationale: impl Into<String>,
        premises: &[ClaimId],
    ) -> Result<ReasonId, Error> {
        self.add_reason(claim, Side::Against, rationale.into(), premises)
    }

    /// All claims that directly or indirectly reference this claim, in breadth-first order.
    /// Includes arguments that have lost support or been withdrawn.
    pub fn dependents(&self, claim: ClaimId) -> Result<Vec<ClaimId>, Error> {
        self.get_claim(claim)?;
        let mut seen = HashSet::from([claim]);
        let mut queue = VecDeque::from([claim]);
        let mut result = Vec::new();
        while let Some(id) = queue.pop_front() {
            for &next in &self.claims[id.index].dependents {
                if seen.insert(next) {
                    result.push(next);
                    queue.push_back(next);
                }
            }
        }
        Ok(result)
    }

    /// Look up the original source or inference, even after it stops counting.
    pub fn reason(&self, id: ReasonId) -> Result<&Ground, Error> {
        Ok(&self.get_claim(id.claim)?.reasons[id.index].ground)
    }

    fn add_reason(
        &mut self,
        claim: ClaimId,
        side: Side,
        source: String,
        premises: &[ClaimId],
    ) -> Result<ReasonId, Error> {
        let reasons = &self.get_claim(claim)?.reasons;
        let mut premises = premises.to_vec();
        for &premise in &premises {
            self.get_claim(premise)?;
        }
        premises.sort_unstable_by_key(|id| id.index);
        premises.dedup();
        if let Some(reason) = reasons.iter().find(|r| {
            r.ground.side == side && r.ground.source == source && r.ground.premises == premises
        }) {
            return Ok(reason.ground.id);
        }
        let id = ReasonId {
            claim,
            index: reasons.len(),
        };
        let downstream = self.dependents(claim)?;
        for &premise in &premises {
            if premise == claim || downstream.contains(&premise) {
                return Err(Error::Cycle {
                    conclusion: claim,
                    premise,
                });
            }
        }
        for premise in &premises {
            let users = &mut self.claims[premise.index].dependents;
            if !users.contains(&claim) {
                users.push(claim);
            }
        }
        self.claims[claim.index].reasons.push(Reason {
            ground: Ground {
                id,
                source,
                side,
                premises,
            },
            history: Vec::new(),
        });
        self.record_update(id, Cause::Added, downstream);
        Ok(id)
    }

    pub fn withdraw(&mut self, id: ReasonId) -> Result<(), Error> {
        self.update_reason(id, Cause::Withdrawn)
    }

    /// Reinstate a withdrawn reason or reverse an accepted objection.
    pub fn restore(&mut self, id: ReasonId) -> Result<(), Error> {
        self.update_reason(id, Cause::Restored)
    }

    /// Accept an objection to this reason. Other uses of its source are independent.
    pub fn undercut(
        &mut self,
        id: ReasonId,
        source: impl Into<String>,
        rationale: impl Into<String>,
    ) -> Result<(), Error> {
        self.update_reason(
            id,
            Cause::Undercut {
                source: source.into(),
                rationale: rationale.into(),
            },
        )
    }

    fn update_reason(&mut self, id: ReasonId, cause: Cause) -> Result<(), Error> {
        let reason = &self.get_claim(id.claim)?.reasons[id.index];
        let last = &reason
            .history
            .last()
            .expect("a reason begins with Added")
            .cause;
        if last.active() == cause.active() {
            if matches!(cause, Cause::Undercut { .. }) && *last != cause {
                return Err(Error::InactiveReason);
            }
            return Ok(());
        }
        self.record_update(id, cause, self.dependents(id.claim)?);
        Ok(())
    }

    fn record_update(&mut self, reason: ReasonId, cause: Cause, downstream: Vec<ClaimId>) {
        self.revision.number += 1;
        let update = Arc::new(Update {
            reason,
            revision: self.revision,
            cause,
        });
        self.claims[reason.claim.index].reasons[reason.index]
            .history
            .push(Arc::clone(&update));
        for id in std::iter::once(reason.claim).chain(downstream) {
            self.claims[id.index].changes.push(Arc::clone(&update));
        }
    }

    pub fn explain(&self, claim: ClaimId) -> Result<Explanation, Error> {
        self.explain_at(claim, self.revision)
    }

    fn validate_revision(&self, claim: ClaimId, revision: Revision) -> Result<&Claim, Error> {
        let record = self.get_claim(claim)?;
        if revision.engine != self.revision.engine {
            return Err(Error::WrongEngine);
        }
        if revision.number < record.created.number {
            return Err(Error::BeforeClaim);
        }
        Ok(record)
    }

    pub fn explain_at(&self, claim: ClaimId, revision: Revision) -> Result<Explanation, Error> {
        self.validate_revision(claim, revision)?;
        Ok(self.evaluate(claim, revision, &[]).explanation())
    }

    /// Preview withdrawal of direct or upstream reasons without writing history.
    pub fn what_if_withdraw(&self, claim: ClaimId, ids: &[ReasonId]) -> Result<Explanation, Error> {
        self.get_claim(claim)?;
        let dependencies = self.dependency_order(claim);
        for id in ids {
            if id.claim.engine != claim.engine {
                return Err(Error::WrongEngine);
            }
            if !dependencies.contains(&id.claim) {
                return Err(Error::WrongClaim);
            }
        }
        Ok(self.evaluate(claim, self.revision, ids).explanation())
    }

    /// Read changes strictly after the supplied snapshot, including intervening writes.
    pub fn watch(&self, claim: ClaimId, revision: Revision) -> Result<Watch, Error> {
        self.validate_revision(claim, revision)?;
        Ok(Watch {
            claim,
            cursor: revision,
        })
    }

    /// Return the next change, or `None` if caught up or given another engine's watch.
    pub fn poll(&self, watch: &mut Watch) -> Option<Change> {
        let claim = self.get_claim(watch.claim).ok()?;
        let start = claim
            .changes
            .partition_point(|u| u.revision.number <= watch.cursor.number);
        for update in &claim.changes[start..] {
            watch.cursor = update.revision;
            let mut previous = update.revision;
            previous.number -= 1;
            let old = self.evaluate(watch.claim, previous, &[]);
            let new = self.evaluate(watch.claim, update.revision, &[]);
            let before = old.explanation();
            let after = new.explanation();
            if before.same_grounds(&after) {
                continue;
            }
            let path = old.path_from(update.reason.claim, &new);
            return Some(Change {
                reason: update.reason,
                cause: update.cause.clone(),
                path,
                before,
                after,
            });
        }
        None
    }
}
