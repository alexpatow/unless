use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};
use unless_sqlite::{Error, Result, Store};
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Search {
    pub query: String,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Fetch {
    pub id: String,
}

fn citation(host: Option<&str>, id: &str, title: &str) -> Result<Value> {
    let host = host.ok_or_else(|| Error::Invalid("citations require HTTP".into()))?;
    Ok(json!({"id":id,"title":title,"url":format!("https://{host}/claims/{id}")}))
}

pub fn search(store: &mut Store, host: Option<&str>, query: &str) -> Result<Value> {
    let graph = store.snapshot()?;
    let results = graph
        .search(query, 20)?
        .into_iter()
        .map(|hit| {
            let id = format!("{}-{}", hit.claim.created_revision, graph.revision());
            let mut item = citation(host, &id, &hit.claim.text)?;
            item["metadata"] = json!({
                "claim": hit.claim.key, "revision": graph.revision(),
                "standing": hit.claim.standing, "matches": hit.matches
            });
            Ok(item)
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(json!({"results":results}))
}

pub fn fetch(store: &mut Store, host: Option<&str>, id: &str) -> Result<Value> {
    let (created, revision) = id
        .split_once('-')
        .and_then(|(c, r)| Some((c.parse().ok()?, r.parse().ok()?)))
        .ok_or_else(|| Error::Invalid("expected a search result id".into()))?;
    let graph = store.snapshot()?;
    let snapshot = graph.citation(created, revision)?;
    let review = graph.review(&snapshot.claim.key, Some(revision), false)?;
    let mut result = citation(host, id, &snapshot.claim.text)?;
    result["metadata"] =
        json!({"claim":snapshot.claim.key,"revision":revision,"standing":snapshot.claim.standing});
    result["text"] = Value::String(serde_json::to_string(&review)?);
    Ok(result)
}
