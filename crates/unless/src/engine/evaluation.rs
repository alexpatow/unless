use std::collections::{HashMap, HashSet, VecDeque};

use super::Engine;
use crate::{ClaimId, Error, Explanation, Ground, ReasonId, Revision, Side, Standing};

pub(super) struct Evaluation<'a> {
    claim: ClaimId,
    revision: Revision,
    active: HashMap<ClaimId, Vec<&'a Ground>>,
}

impl Engine {
    // Visit premises before conclusions. A shared premise is evaluated once,
    // even when an exponential number of paths lead to it.
    pub(super) fn dependency_order(&self, claim: ClaimId) -> Vec<ClaimId> {
        let mut order = Vec::new();
        let mut done = HashSet::new();
        let mut stack = vec![(claim, false)];
        while let Some((id, expanded)) = stack.pop() {
            if done.contains(&id) {
                continue;
            }
            if expanded {
                done.insert(id);
                order.push(id);
            } else {
                stack.push((id, true));
                for reason in &self.claims[id.index].reasons {
                    stack.extend(reason.ground.premises.iter().map(|&id| (id, false)));
                }
            }
        }
        order
    }

    pub(super) fn evaluate(
        &self,
        claim: ClaimId,
        revision: Revision,
        excluded: &[ReasonId],
    ) -> Evaluation<'_> {
        let mut active = HashMap::new();
        let mut supported = HashSet::new();
        for id in self.dependency_order(claim) {
            let grounds: Vec<_> = self.claims[id.index]
                .reasons
                .iter()
                .filter(|reason| reason.active_at(revision))
                .map(|reason| &reason.ground)
                .filter(|ground| !excluded.contains(&ground.id))
                .filter(|ground| ground.premises.iter().all(|p| supported.contains(p)))
                .collect();
            if Standing::from_sides(grounds.iter().map(|g| g.side)) == Standing::Supported {
                supported.insert(id);
            }
            active.insert(id, grounds);
        }
        Evaluation {
            claim,
            revision,
            active,
        }
    }

    /// Supporting observations in the explanation whose individual withdrawal
    /// removes all support. Each candidate is tested against the full graph, so alternatives
    /// that become applicable after withdrawal still count.
    pub fn critical_evidence(&self, claim: ClaimId) -> Result<Vec<ReasonId>, Error> {
        self.critical_evidence_at(claim, self.revision)
    }

    /// Test observations against the alternatives available at a saved revision.
    pub fn critical_evidence_at(
        &self,
        claim: ClaimId,
        revision: Revision,
    ) -> Result<Vec<ReasonId>, Error> {
        let explanation = self.explain_at(claim, revision)?;
        if matches!(
            explanation.standing,
            Standing::Unsupported | Standing::Refuted
        ) {
            return Ok(Vec::new());
        }
        Ok(explanation
            .grounds
            .iter()
            .chain(&explanation.upstream)
            .filter(|g| g.premises.is_empty() && g.side == Side::For)
            .filter(|g| {
                !self.evaluate(claim, revision, &[g.id]).active[&claim]
                    .iter()
                    .any(|other| other.side == Side::For)
            })
            .map(|g| g.id)
            .collect())
    }
}

impl Evaluation<'_> {
    pub(super) fn explanation(&self) -> Explanation {
        let mut seen = HashSet::from([self.claim]);
        let mut queue = VecDeque::from([self.claim]);
        let mut grounds = Vec::new();
        let mut upstream = Vec::new();
        while let Some(id) = queue.pop_front() {
            for &ground in &self.active[&id] {
                if id == self.claim {
                    grounds.push(ground.clone());
                } else {
                    upstream.push(ground.clone());
                }
                for &premise in &ground.premises {
                    if seen.insert(premise) {
                        queue.push_back(premise);
                    }
                }
            }
        }
        Explanation::new(self.claim, self.revision, grounds, upstream)
    }

    // An objection can become applicable and disable the very argument
    // we follow back to it. Follow edges active on either side of the edit.
    pub(super) fn path_from(&self, origin: ClaimId, after: &Self) -> Vec<ClaimId> {
        let mut parent = HashMap::new();
        let mut queue = VecDeque::from([self.claim]);
        while let Some(id) = queue.pop_front() {
            if id == origin {
                break;
            }
            for ground in self.active[&id].iter().chain(&after.active[&id]) {
                for &premise in &ground.premises {
                    if let std::collections::hash_map::Entry::Vacant(entry) = parent.entry(premise)
                    {
                        entry.insert(id);
                        queue.push_back(premise);
                    }
                }
            }
        }
        let mut path = vec![origin];
        let mut id = origin;
        while id != self.claim {
            id = parent[&id];
            path.push(id);
        }
        path
    }
}
