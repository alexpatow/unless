use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use unless_sqlite::{Change, Error, Snapshot};

pub fn error(err: &Error, revision: Option<usize>) -> Value {
    let mut result = json!({"error":err.to_string(),"current_revision":revision});
    let source = if let Error::AtEdit { index, key, source } = err {
        result["edit_index"] = json!(index);
        result["edit_key"] = json!(key);
        source.as_ref()
    } else {
        err
    };
    result["code"] = json!(match source {
        Error::Unknown(kind, key) => {
            result["key"] = json!(key);
            result["kind"] = json!(kind);
            "unknown_key"
        }
        Error::Definition(_) => "definition_conflict",
        Error::Conflict { expected, actual } => {
            result["expected_revision"] = json!(expected);
            result["current_revision"] = json!(actual);
            "revision_conflict"
        }
        Error::RequestConflict => "request_id_conflict",
        Error::UnknownCitation => "unknown_citation",
        Error::NotAuthor(_) => "not_author",
        Error::Revision(n) => {
            result["revision"] = json!(n);
            "unknown_revision"
        }
        Error::BeforeClaim {
            claim,
            created,
            requested,
        } => {
            result["claim"] = json!(claim);
            result["created_revision"] = json!(created);
            result["revision"] = json!(requested);
            "before_creation"
        }
        Error::Cycle { claim, premise } => {
            result["claim"] = json!(claim);
            result["premise"] = json!(premise);
            "cycle"
        }
        Error::InvalidLog(_) | Error::Sqlite(_) | Error::Json(_) => "storage_error",
        _ => "invalid_argument",
    });
    result
}

// Find every immediate premise through which the cause reached the target
// on either side of the change, without enumerating all paths.
fn branches<'a>(view: &'a Snapshot, origin: &'a str) -> BTreeSet<&'a str> {
    let mut users = BTreeMap::<&str, Vec<&str>>::new();
    for g in &view.upstream {
        for key in &g.premises {
            users.entry(key).or_default().push(&g.claim);
        }
    }
    let mut seen = BTreeSet::new();
    let mut stack = vec![origin];
    while let Some(key) = stack.pop() {
        if seen.insert(key)
            && let Some(next) = users.get(key)
        {
            stack.extend(next);
        }
    }
    view.grounds
        .iter()
        .flat_map(|g| &g.premises)
        .map(String::as_str)
        .filter(|k| seen.contains(k))
        .collect()
}

pub fn event(change: &Change, audit: bool) -> Value {
    let origin = &change.path[0];
    let mut paths = branches(&change.before, origin);
    paths.extend(branches(&change.after, origin));
    let mut result = json!(change.before.difference(&change.after));
    result["reason"] = json!(change.reason);
    result["revision"] = json!(change.after.revision);
    result["from"] = json!(change.before.claim.standing);
    result["to"] = json!(change.after.claim.standing);
    result["example_path"] = json!(change.path);
    result["branches"] = json!(paths);
    result["cause"] = json!(change.edit.operation());
    result["author"] = json!(change.origin.author);
    result["recorded_at"] = json!(change.origin.recorded_at);
    if audit {
        result["before"] = json!(change.before);
        result["after"] = json!(change.after);
        result["edit"] = json!(change.edit);
        result["path"] = json!(change.path);
    }
    result
}
