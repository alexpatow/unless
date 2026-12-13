//! Citation IDs bind both revision numbers to one workspace. Possession of
//! an ID never grants access. Resolve it against this caller's memberships.
use crate::access::{Member, Membership};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};
use unless_sqlite::{Error, Result, Store};

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Search {
    pub query: String,
    /// Limit search to one workspace. Omit to discover across all your workspaces.
    pub workspace: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Fetch {
    pub id: String,
}

fn citation(host: Option<&str>, id: &str, title: &str) -> Value {
    let url = match host {
        Some(host) => format!("https://{host}/claims/{id}"),
        None => format!("unless://claims/{id}"),
    };
    json!({"id":id,"title":title,"url":url})
}

pub fn search(memberships: Vec<Membership>, host: Option<&str>, query: &str) -> Result<Value> {
    const LIMIT: usize = 20;
    let mut groups = Vec::new();
    for membership in memberships {
        let space = membership.space;
        let mut store = space.store()?;
        let graph = store.snapshot()?;
        let scope = URL_SAFE_NO_PAD.encode(&space.scope);
        let mut group = Vec::new();
        for hit in graph.search(query, LIMIT)? {
            let id = format!(
                "{scope}.{}.{}",
                hit.claim.created_revision,
                graph.revision()
            );
            let mut item = citation(host, &id, &hit.claim.text);
            item["metadata"] = json!({
                "workspace":space.id, "claim":hit.claim.key, "revision":graph.revision(),
                "kind":hit.claim.kind, "author":hit.claim.origin.author, "recorded_at":hit.claim.origin.recorded_at,
                "standing":hit.claim.standing, "matches":hit.matches,
            });
            group.push(item);
        }
        groups.push(group.into_iter());
    }
    // Interleave so a full page from one workspace cannot crowd out every other match.
    let mut results = Vec::new();
    while results.len() < LIMIT {
        let before = results.len();
        results.extend(
            groups
                .iter_mut()
                .filter_map(Iterator::next)
                .take(LIMIT - before),
        );
        if results.len() == before {
            break;
        }
    }
    Ok(json!({"results":results}))
}

pub struct Citation {
    pub workspace: String,
    id: String,
    created: usize,
    revision: usize,
}

impl Citation {
    pub fn resolve(member: &Member, id: String) -> Option<Self> {
        let mut parts = id.split('.');
        let scope = parts.next()?;
        let created = parts.next()?.parse().ok()?;
        let revision = parts.next()?.parse().ok()?;
        if format!("{scope}.{created}.{revision}") != id {
            return None;
        }
        let workspace = member
            .spaces
            .values()
            .find(|m| URL_SAFE_NO_PAD.encode(&m.space.scope) == scope)?
            .space
            .id
            .clone();
        Some(Self {
            workspace,
            id,
            created,
            revision,
        })
    }

    pub fn fetch(self, store: &mut Store, host: Option<&str>) -> Result<Value> {
        let graph = store.snapshot()?;
        let snapshot = graph
            .citation(self.created, self.revision)
            .map_err(|_| Error::UnknownCitation)?;
        let review = graph.review(&snapshot.claim.key, Some(self.revision), false)?;
        let mut result = citation(host, &self.id, &snapshot.claim.text);
        result["metadata"] = json!({
            "workspace": self.workspace, "claim":snapshot.claim.key, "revision":self.revision,
            "kind":snapshot.claim.kind, "author":snapshot.claim.origin.author,"recorded_at":snapshot.claim.origin.recorded_at,
            "standing":snapshot.claim.standing
        });
        result["text"] = Value::String(serde_json::to_string(&review)?);
        Ok(result)
    }
}
