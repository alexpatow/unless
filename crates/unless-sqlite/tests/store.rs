use serde_json::json;
use tempfile::tempdir;
use unless_sqlite::{Edit, Error, Side, Store};

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn claim(key: &str) -> Edit {
    Edit::Claim {
        key: key.into(),
        text: key.into(),
    }
}

fn reason(key: &str, claim: &str, premises: &[&str]) -> Edit {
    Edit::Reason {
        key: key.into(),
        claim: claim.into(),
        source: key.into(),
        side: Side::For,
        premises: premises.iter().map(|s| s.to_string()).collect(),
    }
}

#[test]
fn replay_preserves_keys_preview_and_watch_history() -> TestResult {
    let dir = tempdir()?;
    let path = dir.path().join("cern.sqlite3");
    let mut store = Store::open(&path)?;
    let receipt = store.apply(
        Some(0),
        &[
            claim("particle"),
            reason("atlas", "particle", &[]),
            reason("cms", "particle", &[]),
        ],
    )?;
    assert_eq!(receipt.revisions, [1, 2, 3]);
    let graph = store.snapshot()?;
    let before = graph.explain("particle", None)?;
    assert!(graph.critical_evidence("particle")?.is_empty());
    assert_eq!(
        graph
            .what_if_withdraw("particle", &["atlas".into(), "cms".into()])?
            .claim
            .standing,
        "Unsupported"
    );
    assert_eq!(graph.revision(), 3);
    store.apply(
        Some(3),
        &[Edit::Withdraw {
            reason: "atlas".into(),
        }],
    )?;
    drop(store);
    let mut reopened = Store::open(&path)?;
    let graph = reopened.snapshot()?;
    assert_eq!(json!(graph.explain("particle", Some(3))?), json!(before));
    assert_eq!(graph.critical_evidence("particle")?[0].key, "cms");
    let changes = graph.changes_since("particle", 1, 10)?;
    assert_eq!(changes.len(), 3);
    assert!(changes[0].standing_changed);
    assert!(!changes[1].standing_changed && changes[1].grounds_changed);
    assert_eq!(changes[2].reason, "atlas");
    assert_eq!(changes[2].before.revision, 3);
    assert_eq!(changes[2].after.revision, 4);
    assert!(graph.changes_since("particle", 4, 10)?.is_empty());
    assert!(matches!(
        graph.explain("particle", Some(5)),
        Err(Error::Revision(5))
    ));
    Ok(())
}

#[test]
fn two_connections_refresh_and_reject_a_stale_writer() -> TestResult {
    let dir = tempdir()?;
    let path = dir.path().join("ingenuity.sqlite3");
    let mut a = Store::open(&path)?;
    let mut b = Store::open(&path)?;
    a.apply(
        Some(0),
        &[
            claim("plan"),
            claim("landing"),
            claim("ready"),
            reason("transition", "ready", &["landing", "plan"]),
            reason("approved", "plan", &[]),
        ],
    )?;
    let landing = reason("flight5", "landing", &[]);
    assert!(matches!(
        b.apply(Some(0), std::slice::from_ref(&landing)),
        Err(Error::Conflict { actual: 5, .. })
    ));
    assert_eq!(b.snapshot()?.reasons("ready")?[0].blocked_by, ["landing"]);
    b.apply(Some(5), &[landing])?;
    let graph = a.snapshot()?;
    assert_eq!(graph.explain("ready", None)?.claim.standing, "Supported");
    assert_eq!(graph.dependents("landing")?[0].key, "ready");
    assert_eq!(
        graph.changes_since("ready", 5, 1)?[0].path,
        ["landing", "ready"]
    );
    assert_eq!(graph.list("La", Some("landing"), 1)?[0].key, "plan");
    Ok(())
}

#[test]
fn invalid_batch_does_not_leak_partial_engine_state() -> TestResult {
    let mut db = Store::open(":memory:")?;
    db.apply(None, &[claim("a"), claim("b")])?;
    let cycle = [reason("first", "a", &["b"]), reason("second", "b", &["a"])];
    assert!(matches!(
        db.apply(None, &cycle),
        Err(Error::AtEdit { index:1,source,.. }) if matches!(*source,Error::Cycle{ref claim,ref premise} if claim=="b" && premise=="a")
    ));
    assert_eq!(db.snapshot()?.revision(), 2);
    assert!(db.snapshot()?.reasons("a")?.is_empty());
    assert!(
        db.apply(None, &[claim("c"), reason("unknown", "missing", &[])])
            .is_err()
    );
    assert!(db.snapshot()?.explain("c", None).is_err());
    let r = reason("first", "a", &["b"]);
    db.apply(Some(2), std::slice::from_ref(&r))?;
    assert!(db.apply(None, &[reason("first", "b", &[])]).is_err());
    assert!(db.apply(None, &[reason("first", "a", &[])]).is_err());
    assert_eq!(db.apply(Some(3), &[r])?.revision, 3);
    assert!(db.snapshot()?.reasons("b")?.is_empty());
    Ok(())
}

#[test]
fn opposition_and_objections_survive_restart_and_retries() -> TestResult {
    let dir = tempdir()?;
    let path = dir.path().join("netflix.sqlite3");
    let mut store = Store::open(&path)?;
    let forecast = reason("guidance", "growth", &[]);
    let mut report = reason("actuals", "growth", &[]);
    if let Edit::Reason { side, .. } = &mut report {
        *side = Side::Against
    }
    let objection = Edit::Undercut {
        reason: "guidance".into(),
        source: "Q1".into(),
        rationale: "Actuals supersede guidance".into(),
    };
    store.apply(
        None,
        &[claim("growth"), forecast.clone(), report, objection.clone()],
    )?;
    assert_eq!(store.apply(None, &[forecast, objection])?.revision, 4);
    drop(store);
    let mut store = Store::open(&path)?;
    let g = store.snapshot()?;
    assert_eq!(g.explain("growth", Some(3))?.claim.standing, "Contested");
    assert_eq!(g.explain("growth", None)?.claim.standing, "Refuted");
    assert!(!g.reasons("growth")?[1].enabled);
    store.apply(
        None,
        &[Edit::Restore {
            reason: "guidance".into(),
        }],
    )?;
    assert_eq!(
        store.snapshot()?.explain("growth", None)?.claim.standing,
        "Contested"
    );
    Ok(())
}

#[test]
fn refuses_other_databases_and_broken_history() -> TestResult {
    let dir = tempdir()?;
    let path = dir.path().join("other.sqlite3");
    let db = rusqlite::Connection::open(&path)?;
    db.execute_batch("CREATE TABLE unrelated(a TEXT)")?;
    assert!(matches!(Store::open(&path), Err(Error::InvalidLog(_))));
    let path = dir.path().join("graph.sqlite3");
    Store::open(&path)?.apply(None, &[claim("a"), claim("b")])?;
    rusqlite::Connection::open(&path)?.execute("DELETE FROM edits WHERE revision=1", [])?;
    assert!(matches!(Store::open(&path), Err(Error::InvalidLog(_))));
    Ok(())
}

#[test]
fn retry_receipts_survive_restart_and_later_edits() -> TestResult {
    let dir = tempdir()?;
    let path = dir.path().join("retry.sqlite3");
    let mut store = Store::open(&path)?;
    store.apply(None, &[claim("p"), reason("a", "p", &[])])?;
    let edits = [
        Edit::Withdraw { reason: "a".into() },
        Edit::Restore { reason: "a".into() },
    ];
    let saved = store.apply_request(Some(2), &edits, Some("one"))?;
    assert_eq!(saved.revisions, [3, 4]);
    assert!(saved.changed.is_empty() && saved.grounds_only.is_empty());
    assert_eq!(store.snapshot()?.changes_since("p", 2, 10)?.len(), 2);
    store.apply(None, &[claim("other")])?;
    drop(store);
    let mut store = Store::open(&path)?;
    assert_eq!(
        json!(saved),
        json!(store.apply_request(Some(2), &edits, Some("one"))?)
    );
    assert!(matches!(
        store.apply_request(Some(2), &edits[..1], Some("one")),
        Err(Error::RequestConflict)
    ));
    assert_eq!(store.snapshot()?.revision(), 5);
    assert_eq!(store.apply_request(None, &edits, Some("two"))?.revision, 7);
    assert!(
        store
            .apply_request(
                None,
                &[claim("x"), reason("y", "missing", &[])],
                Some("failed")
            )
            .is_err()
    );
    assert_eq!(
        store
            .apply_request(None, &[claim("x")], Some("failed"))?
            .revision,
        8
    );
    Ok(())
}

#[test]
fn preview_and_impact_are_pinned_to_the_same_pair_of_revisions() -> TestResult {
    let mut store = Store::open(":memory:")?;
    let edits = (0..51)
        .map(|i| claim(&format!("p{i:02}")))
        .collect::<Vec<_>>();
    let preview = store.preview(Some(0), &edits, None)?;
    assert_eq!(store.snapshot()?.revision(), 0);
    let first = store.apply(Some(0), &edits)?;
    assert_eq!(json!(preview), json!(first));
    assert!(first.has_more);
    assert_eq!(first.changed.len(), 50);
    assert_eq!(first.next_after.as_deref(), Some("p49"));
    store.apply(None, &[reason("new", "p50", &[])])?;
    let next = store
        .snapshot()?
        .impact(0, 51, first.next_after.as_deref())?;
    assert!(!next.has_more);
    assert_eq!(next.changed.len(), 1);
    assert_eq!(next.changed[0].claim, "p50");
    assert_eq!(next.changed[0].to, "Unsupported");
    assert!(store.preview(Some(0), &edits, None).is_err());
    Ok(())
}

#[test]
fn shared_blockers_replay_the_objection_only_after_it_arrived() -> TestResult {
    let mut store = Store::open(":memory:")?;
    store.apply(
        None,
        &[
            claim("power"),
            claim("buoy"),
            claim("forest"),
            claim("trip"),
            reason("water", "buoy", &["power"]),
            reason("land", "forest", &["power"]),
            reason("via_water", "trip", &["buoy"]),
            reason("via_land", "trip", &["forest"]),
        ],
    )?;
    let chip = reason("chip", "power", &[]);
    let preview = store.preview(Some(8), std::slice::from_ref(&chip), None)?;
    assert_eq!(preview.changed.len(), 4);
    assert!(store.snapshot()?.critical_at("trip", 8)?.is_empty());
    assert_eq!(json!(preview), json!(store.apply(Some(8), &[chip])?));
    let second = store.apply(None, &[reason("independent", "power", &[])])?;
    assert_eq!(second.grounds_only, ["buoy", "forest", "power", "trip"]);
    let mut contrary = reason("bench", "power", &[]);
    if let Edit::Reason { side, .. } = &mut contrary {
        *side = Side::Against;
    }
    store.apply(
        None,
        &[
            contrary,
            Edit::Undercut {
                reason: "bench".into(),
                source: "calibration".into(),
                rationale: "Different workload".into(),
            },
        ],
    )?;
    let g = store.snapshot()?;
    let review = json!(g.review("trip", Some(11), false)?);
    assert_eq!(review["blockers"].as_object().unwrap().len(), 3);
    assert_eq!(review["blocker_paths"].as_array().unwrap().len(), 4);
    assert_eq!(review["blockers"]["power"]["standing"], "Contested");
    assert!(!review.to_string().contains("calibration"));
    assert_eq!(g.critical_at("trip", 9)?[0].key, "chip");
    assert!(g.critical_at("trip", 10)?.is_empty());
    let resolved = json!(g.review("power", Some(12), false)?);
    assert_eq!(resolved["reasons"][0]["last_edit"]["source"], "calibration");
    assert_eq!(
        g.discover("different workload", None, 50)?[0].matches[0].revision,
        Some(12)
    );
    assert!(g.review("trip", None, false)?.blockers.is_empty());
    Ok(())
}
