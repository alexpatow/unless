use super::{Graph, Reason, Result, Snapshot};
use crate::{Claim, Side};
use serde::Serialize;
use std::collections::{BTreeMap, VecDeque};

#[derive(Serialize)]
pub struct Blocker {
    #[serde(flatten)]
    pub claim: Claim,
    pub reasons: Vec<Reason>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub upstream: Vec<crate::Evidence>,
}

#[derive(Serialize)]
pub struct Review {
    #[serde(flatten)]
    pub snapshot: Snapshot,
    /// Unavailable direct reasons, plus active ones when audit was requested.
    pub reasons: Vec<Reason>,
    pub blockers: BTreeMap<String, Blocker>,
    pub blocker_paths: Vec<Vec<String>>,
    pub truncated: bool,
}

impl Graph {
    /// Walk failed arguments at one revision. A shared blocker appears once;
    /// the edges and path prefixes preserve the different routes to it.
    pub fn review(&self, key: &str, revision: Option<usize>, audit: bool) -> Result<Review> {
        const LIMIT: usize = 50;
        let snapshot = self.explain(key, revision)?;
        let revision = snapshot.revision;
        let mut reasons = self.reasons_at(key, revision)?;
        if !audit {
            reasons.retain(|reason| !reason.enabled || !reason.blocked_by.is_empty());
        }
        let mut blockers = BTreeMap::new();
        let mut blocker_paths = Vec::new();
        let mut queue = VecDeque::new();
        let mut truncated = false;
        let enqueue = |path: &[String],
                       reasons: &[Reason],
                       queue: &mut VecDeque<Vec<String>>,
                       remaining: usize| {
            let mut keys = std::collections::BTreeSet::new();
            for reason in reasons
                .iter()
                .filter(|r| r.enabled && r.evidence.side == Side::For)
            {
                for next in &reason.blocked_by {
                    if keys.insert(next) {
                        if queue.len() >= remaining {
                            return true;
                        }
                        let mut branch = path.to_vec();
                        branch.push(next.clone());
                        queue.push_back(branch);
                    }
                }
            }
            false
        };
        truncated |= enqueue(&[key.into()], &reasons, &mut queue, LIMIT);
        while let Some(path) = queue.pop_front() {
            let key = path.last().expect("nonempty path");
            if !blockers.contains_key(key) {
                let view = self.explain(key, Some(revision))?;
                let reasons = self.reasons_at(key, revision)?;
                truncated |= enqueue(&path, &reasons, &mut queue, LIMIT - blocker_paths.len() - 1);
                blockers.insert(
                    key.clone(),
                    Blocker {
                        claim: view.claim,
                        reasons,
                        upstream: view.upstream,
                    },
                );
            }
            blocker_paths.push(path);
        }
        Ok(Review {
            snapshot,
            reasons,
            blockers,
            blocker_paths,
            truncated,
        })
    }
}
