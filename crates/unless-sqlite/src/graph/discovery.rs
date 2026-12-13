use super::{Claim, Edit, Error, Graph, Result};
use serde::Serialize;

#[derive(Serialize)]
pub struct Match {
    pub field: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revision: Option<usize>,
}

#[derive(Serialize)]
pub struct Hit {
    #[serde(flatten)]
    pub claim: Claim,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub matches: Vec<Match>,
}

impl Graph {
    /// Search active grounds for citation clients. Preserve creation order.
    pub fn search(&self, query: &str, limit: usize) -> Result<Vec<Hit>> {
        let terms: Vec<_> = query.split_whitespace().map(str::to_lowercase).collect();
        if terms.is_empty() {
            return Err(Error::Invalid("supply a search query".into()));
        }
        let mut hits = Vec::new();
        for entry in &self.edits {
            if hits.len() == limit {
                break;
            }
            if let Edit::Claim { key, .. } | Edit::Decision { key, .. } = &entry.edit
                && let Some(hit) = self.find(key, &terms, false)?
            {
                hits.push(hit);
            }
        }
        Ok(hits)
    }

    pub fn list(&self, query: &str, after: Option<&str>, limit: usize) -> Result<Vec<Claim>> {
        Ok(self
            .discover(query, after, limit)?
            .into_iter()
            .map(|hit| hit.claim)
            .collect())
    }

    /// Key-ordered discovery also covers withdrawn observations and corrections.
    pub fn discover(&self, query: &str, after: Option<&str>, limit: usize) -> Result<Vec<Hit>> {
        let terms = if query.trim().is_empty() {
            Vec::new()
        } else {
            vec![query.to_lowercase()]
        };
        let mut hits = Vec::new();
        for key in self.claims.keys() {
            if hits.len() == limit {
                break;
            }
            if after.is_some_and(|cursor| key.as_str() <= cursor) {
                continue;
            }
            if let Some(hit) = self.find(key, &terms, true)? {
                hits.push(hit);
            }
        }
        Ok(hits)
    }

    fn find(&self, key: &str, terms: &[String], history: bool) -> Result<Option<Hit>> {
        let view = self.explain(key, None)?;
        if terms.is_empty() {
            return Ok(Some(Hit {
                claim: view.claim,
                matches: Vec::new(),
            }));
        }
        let mut found = vec![false; terms.len()];
        let mut matches = Vec::new();
        let mut check = |field, reason: Option<&str>, revision, text: &str| {
            let text = text.to_lowercase();
            let mut matched = false;
            for (i, t) in terms.iter().enumerate() {
                if text.contains(t) {
                    found[i] = true;
                    matched = true;
                }
            }
            if matched {
                matches.push(Match {
                    field,
                    reason: reason.map(String::from),
                    revision,
                });
            }
        };
        check("key", None, None, key);
        check("text", None, None, &view.claim.text);
        for g in view.grounds.iter().chain(&view.upstream) {
            let field = if g.claim == key { "direct" } else { "upstream" };
            check(
                field,
                Some(&g.key),
                None,
                &format!("{} {}", g.key, g.source),
            );
        }
        if history {
            let claim = self.claim(key)?;
            for (reason, id) in self.reasons.iter().filter(|(_, id)| id.claim() == claim) {
                let ground = self.engine.reason(*id)?;
                if !view.grounds.iter().any(|g| g.key == *reason) {
                    check(
                        "inactive",
                        Some(reason),
                        None,
                        &format!("{reason} {}", ground.source),
                    );
                }
                for &i in &self.history[id] {
                    if let Edit::Undercut {
                        source, rationale, ..
                    } = &self.edits[i].edit
                    {
                        check(
                            "undercut",
                            Some(reason),
                            Some(i + 1),
                            &format!("{source} {rationale}"),
                        );
                    }
                }
            }
        }
        matches.sort_by(|a, b| (&a.field, &a.reason).cmp(&(&b.field, &b.reason)));
        Ok(found.iter().all(|&b| b).then_some(Hit {
            claim: view.claim,
            matches,
        }))
    }
}
