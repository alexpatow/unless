use serde_json::json;
use tempfile::tempdir;
use unless_sqlite::{Actor, Edit, Error, Side, Store};

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn actor(name: &str) -> Actor {
    Actor {
        id: name.to_lowercase(),
        name: name.to_string(),
    }
}

fn claim(key: &str) -> Edit {
    Edit::Claim {
        key: key.into(),
        text: key.into(),
    }
}

fn decision(key: &str) -> Edit {
    Edit::Decision {
        key: key.into(),
        text: "Open diligence".into(),
    }
}

fn reason(key: &str, claim: &str, premises: &[&str]) -> Edit {
    Edit::Reason {
        key: key.into(),
        claim: claim.into(),
        side: Side::For,
        source: key.into(),
        premises: premises.iter().map(|k| k.to_string()).collect(),
    }
}

#[test]
fn the_same_file_scopes_every_revision_and_retry_to_the_right_actor_and_workspace() -> TestResult {
    let dir = tempdir()?;
    let path = dir.path().join("test.sqlite3");
    let ada = actor("Ada");
    let bob = actor("Bob");
    let mut a = Store::open_workspace(&path, "a")?;
    let mut b = Store::open_workspace(&path, "b")?;
    let another_reader = Store::open_workspace(&path, "a")?;
    assert_eq!(another_reader.latest_revision()?, 0);
    let save_a = [claim("a"), reason("evidence", "a", &[])];
    let save_b = [claim("b")];
    let first = a.apply_as(&ada, Some(0), &save_a, Some("same"))?;
    b.apply_as(&ada, Some(0), &save_b, Some("same"))?;
    a.apply_as(&bob, Some(2), &[claim("other")], Some("same"))?;
    assert_eq!(another_reader.latest_revision()?, 3);
    assert_eq!(b.latest_revision()?, 1);
    drop(another_reader);
    assert_eq!(a.snapshot()?.revision(), 3);
    assert_eq!(b.snapshot()?.revision(), 1);
    drop(a);
    drop(b);
    let mut a = Store::open_workspace(&path, "a")?;
    let mut b = Store::open_workspace(&path, "b")?;
    assert_eq!(
        json!(first),
        json!(a.apply_as(&ada, Some(0), &save_a, Some("same"))?)
    );
    assert!(matches!(
        b.apply_as(&ada, Some(0), &save_a, Some("same")),
        Err(Error::RequestConflict)
    ));
    assert!(b.snapshot()?.search("evidence", 20)?.is_empty());
    assert_eq!(b.snapshot()?.citation(1, 1)?.claim.key, "b");
    let graph = a.snapshot()?;
    assert_eq!(graph.citation(1, 1)?.claim.key, "a");
    assert_eq!(graph.explain("other", None)?.claim.origin.author, bob);
    assert_eq!(graph.explain("a", None)?.grounds[0].origin.author, ada);
    assert!(graph.explain("b", None).is_err());
    Ok(())
}

#[test]
fn duplicate_and_rejected_batches_cannot_take_credit_or_change_a_colleagues_decision() -> TestResult
{
    let ada = actor("Ada");
    let bob = actor("Bob");
    let original = [
        claim("fact"),
        reason("source", "fact", &[]),
        decision("go"),
        reason("rule", "go", &["fact"]),
    ];
    let mut store = Store::open(":memory:")?;
    store.apply_as(&ada, None, &original, None)?;
    let duplicate = store.apply_as(&bob, Some(4), &original[..2], None)?;
    assert_eq!(duplicate.revision, 4);
    for edit in [
        decision("go"),
        reason("extra", "go", &[]),
        Edit::Withdraw {
            reason: "rule".into(),
        },
        Edit::Restore {
            reason: "source".into(),
        },
        Edit::Undercut {
            reason: "source".into(),
            source: "abc".into(),
            rationale: "why".into(),
        },
    ] {
        let edits = [claim("should-rollback"), edit];
        for result in [
            store.preview_as(&bob, None, &edits, None),
            store.apply_as(&bob, None, &edits, Some("retry")),
        ] {
            assert!(
                matches!(result,Err(Error::AtEdit{index:1,source,..}) if matches!(*source,Error::NotAuthor(_)))
            );
        }
        let graph = store.snapshot()?;
        assert_eq!(graph.revision(), 4);
        assert!(graph.explain("should-rollback", None).is_err());
        assert_eq!(graph.explain("fact", None)?.grounds[0].origin.author, ada);
        assert_eq!(graph.explain("go", None)?.claim.standing, "Supported");
    }
    assert!(store.apply_as(&bob, None, &[claim("go")], None).is_err());
    // An objection is a distinct, attributed reason. It never rewrites the original observation.
    let mut objection = reason("other", "fact", &[]);
    if let Edit::Reason { side, .. } = &mut objection {
        *side = Side::Against;
    }
    let receipt = store.apply_as(&bob, None, &[objection], Some("retry"))?;
    assert_eq!(receipt.affected_decisions[0].owner, ada);
    assert_eq!(receipt.affected_decisions[0].to, "Unsupported");
    let graph = store.snapshot()?;
    assert_eq!(graph.explain("fact", None)?.claim.standing, "Contested");
    assert_eq!(graph.explain("fact", Some(4))?.grounds.len(), 1);
    assert_eq!(graph.changes_since("go", 4, 1)?[0].origin.author, bob);
    Ok(())
}

#[test]
fn reviewers_see_changes_to_grounds_and_reversals_with_a_pinned_cursor() -> TestResult {
    let ada = actor("Ada");
    let bob = actor("Bob");
    let mut store = Store::open(":memory:")?;
    store.apply_as(
        &ada,
        None,
        &[
            claim("fact"),
            reason("a", "fact", &[]),
            decision("go"),
            reason("rule", "go", &["fact"]),
        ],
        None,
    )?;
    let receipt = store.apply_as(&bob, None, &[reason("b", "fact", &[])], None)?;
    assert_eq!(receipt.affected_decisions.len(), 1);
    let impact = &receipt.affected_decisions[0];
    assert_eq!(impact.from.as_deref(), Some(impact.to.as_str()));
    assert_eq!(impact.owner, ada);
    store.apply_as(&bob, None, &[Edit::Withdraw { reason: "b".into() }], None)?;
    let graph = store.snapshot()?;
    assert!(graph.impact(4, 6, None)?.affected_decisions.is_empty());
    let mine = graph.decisions(Some("ada"), Some(4), 6, None, 20)?;
    assert_eq!(mine.len(), 1);
    let event = mine[0].first_change.as_ref().unwrap();
    assert_eq!(event.revision, 5);
    assert_eq!(event.cause, "reason");
    assert_eq!(event.example_path, ["fact", "go"]);
    assert_eq!(event.origin.author, bob);
    assert_eq!(event.from, "Supported");
    assert_eq!(event.to, "Supported");
    assert!(
        graph
            .decisions(Some("bob"), Some(4), 6, None, 20)?
            .is_empty()
    );
    assert!(graph.decisions(None, Some(4), 4, None, 20)?.is_empty());
    assert!(graph.decisions(None, Some(6), 6, None, 20)?.is_empty());
    assert!(graph.decisions(None, Some(7), 6, None, 20).is_err());
    assert!(graph.decisions(None, None, 7, None, 20).is_err());
    let when = graph
        .explain("fact", Some(5))?
        .grounds
        .into_iter()
        .find(|e| e.key == "b")
        .unwrap()
        .origin;
    assert_eq!(when.author, bob);
    assert!(when.recorded_at.is_some());
    let later = graph.review("fact", None, false)?;
    assert_eq!(later.reasons[0].last_edit_revision, 6);
    assert_eq!(later.reasons[0].last_edit_origin.author, bob);
    Ok(())
}

#[test]
fn v1_is_refused_without_reassigning_or_altering_old_data() -> TestResult {
    let dir = tempdir()?;
    let path = dir.path().join("single.sqlite3");
    let original = rusqlite::Connection::open(&path)?;
    original.execute_batch(
        "PRAGMA application_id=0x554E4C53; PRAGMA user_version=1;
        CREATE TABLE edits(revision INTEGER PRIMARY KEY,body TEXT NOT NULL);
        INSERT INTO edits VALUES(1,'old');",
    )?;
    drop(original);
    let bytes = std::fs::read(&path)?;
    assert!(matches!(
        Store::open_workspace(&path, "firm"),
        Err(Error::InvalidLog(_))
    ));
    assert_eq!(bytes, std::fs::read(&path)?);
    Ok(())
}
