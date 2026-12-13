mod arguments;

use unless::{Cause, Engine, Error, Side, Standing};

#[test]
fn an_objection_changes_only_the_disputed_use_of_a_source() -> Result<(), Error> {
    let mut engine = Engine::new();
    let archive = engine.claim("The converter handles our archive");
    let plain = engine.claim("The converter handles plain text");
    let benchmark = engine.support(archive, "benchmark")?;
    let trial = engine.support(archive, "trial")?;
    engine.support(plain, "benchmark")?;
    let before = engine.explain(archive)?;
    let mut other = engine.watch(plain, before.revision)?;

    engine.undercut(benchmark, "protocol", "Excluded nested tables")?;
    let mut watch = engine.watch(archive, before.revision)?;
    let event = engine.poll(&mut watch).unwrap();
    assert_eq!(event.before, before);
    assert_eq!(event.after, engine.explain(archive)?);
    assert_eq!(event.reason, benchmark);
    assert_eq!(
        event.cause,
        Cause::Undercut {
            source: "protocol".into(),
            rationale: "Excluded nested tables".into(),
        }
    );
    assert!(event.grounds_changed());
    assert!(!event.standing_changed());
    assert_eq!(event.after.grounds.len(), 1);
    assert_eq!(event.after.grounds[0].id, trial);
    assert_eq!(engine.explain(plain)?.standing, Standing::Supported);
    assert_eq!(engine.poll(&mut other), None);
    Ok(())
}

#[test]
fn opposing_reasons_are_independent_of_support() -> Result<(), Error> {
    let mut engine = Engine::new();
    let claim = engine.claim("The forecast holds");
    assert_eq!(engine.explain(claim)?.standing, Standing::Unsupported);
    let yes = engine.support(claim, "report")?;
    let no = engine.oppose(claim, "report")?;
    assert_ne!(yes, no);
    let both = engine.explain(claim)?;
    assert_eq!(both.standing, Standing::Contested);
    assert_eq!(both.grounds[1].side, Side::Against);
    engine.withdraw(yes)?;
    assert_eq!(engine.explain(claim)?.standing, Standing::Refuted);
    engine.restore(yes)?;
    assert_eq!(engine.explain(claim)?.grounds, both.grounds);
    engine.withdraw(no)?;
    assert_eq!(engine.explain(claim)?.standing, Standing::Supported);
    assert_eq!(engine.explain_at(claim, both.revision)?, both);
    Ok(())
}

#[test]
fn preview_changes_neither_history_nor_the_subscriber() -> Result<(), Error> {
    let mut engine = Engine::new();
    let claim = engine.claim("Ready");
    let a = engine.support(claim, "A")?;
    let b = engine.support(claim, "B")?;
    let before = engine.explain(claim)?;
    let mut watch = engine.watch(claim, before.revision)?;
    let preview = engine.what_if_withdraw(claim, &[a, b, a])?;
    assert_eq!(preview.standing, Standing::Unsupported);
    assert_eq!(engine.explain(claim)?, before);
    assert_eq!(engine.poll(&mut watch), None);
    engine.withdraw(a)?;
    engine.withdraw(b)?;
    assert!(!engine.poll(&mut watch).unwrap().standing_changed());
    let last = engine.poll(&mut watch).unwrap();
    assert!(last.standing_changed());
    assert_eq!(last.after.standing, preview.standing);
    assert_eq!(engine.explain_at(claim, before.revision)?, before);
    Ok(())
}

#[test]
fn replay_skips_unrelated_writes_and_resumes_after_the_last_seen_revision() -> Result<(), Error> {
    let mut engine = Engine::new();
    let claim = engine.claim("Build passes");
    let start = engine.explain(claim)?.revision;
    let a = engine.support(claim, "A")?;
    let mut watch = engine.watch(claim, start)?;
    let first = engine.poll(&mut watch).unwrap();
    assert_eq!(engine.poll(&mut watch), None);

    let other = engine.claim("Another build passes");
    engine.support(other, "A")?;
    let b = engine.oppose(claim, "B")?;
    engine.withdraw(a)?;
    engine.restore(a)?;
    let mut resumed = engine.watch(claim, first.after.revision)?;
    let mut replay = engine.watch(claim, start)?;
    assert_eq!(engine.poll(&mut replay), Some(first));
    for (reason, cause) in [
        (b, Cause::Added),
        (a, Cause::Withdrawn),
        (a, Cause::Restored),
    ] {
        let event = engine.poll(&mut watch).unwrap();
        assert_eq!(event.reason, reason);
        assert_eq!(event.cause, cause);
        assert_eq!(
            event.before,
            engine.explain_at(claim, event.before.revision)?
        );
        assert_eq!(event.after, engine.explain_at(claim, event.after.revision)?);
        assert_eq!(engine.poll(&mut resumed).as_ref(), Some(&event));
        assert_eq!(engine.poll(&mut replay), Some(event));
    }
    assert_eq!(engine.poll(&mut watch), None);
    Ok(())
}

#[test]
fn retries_leave_inactive_reasons_and_the_revision_alone() -> Result<(), Error> {
    let mut engine = Engine::new();
    let claim = engine.claim("Ready");
    let id = engine.support(claim, "trial")?;
    engine.undercut(id, "review", "wrong sample")?;
    let before = engine.explain(claim)?;
    let mut watch = engine.watch(claim, before.revision)?;
    assert_eq!(engine.support(claim, "trial")?, id);
    engine.undercut(id, "review", "wrong sample")?;
    assert_eq!(
        engine.undercut(id, "other", "different"),
        Err(Error::InactiveReason)
    );
    assert_eq!(engine.explain(claim)?, before);
    assert_eq!(engine.poll(&mut watch), None);
    engine.restore(id)?;
    engine.restore(id)?;
    assert_eq!(
        engine.poll(&mut watch).unwrap().after.standing,
        Standing::Supported
    );
    engine.withdraw(id)?;
    engine.withdraw(id)?;
    assert_eq!(engine.poll(&mut watch).unwrap().cause, Cause::Withdrawn);
    assert_eq!(engine.poll(&mut watch), None);
    Ok(())
}

#[test]
fn invalid_handles_cannot_read_or_change_a_different_claim() -> Result<(), Error> {
    let mut engine = Engine::new();
    let a = engine.claim("Ready");
    let early = engine.explain(a)?.revision;
    let b = engine.claim("Ready");
    assert_ne!(a, b);
    assert_eq!(engine.claim_text(b)?, "Ready");
    assert_eq!(engine.explain_at(b, early), Err(Error::BeforeClaim));
    assert!(matches!(engine.watch(b, early), Err(Error::BeforeClaim)));
    let reason = engine.support(b, "review")?;
    assert_eq!(
        engine.what_if_withdraw(a, &[reason]),
        Err(Error::WrongClaim)
    );

    let mut other = Engine::new();
    let foreign = other.claim("Ready");
    let snapshot = other.explain(foreign)?;
    let mut watch = other.watch(foreign, snapshot.revision)?;
    let foreign_reason = other.support(foreign, "report")?;
    let original = engine.explain(b)?;
    assert_eq!(
        engine.what_if_withdraw(b, &[reason, foreign_reason]),
        Err(Error::WrongEngine)
    );
    assert_eq!(engine.withdraw(foreign_reason), Err(Error::WrongEngine));
    assert_eq!(engine.support(foreign, "trial"), Err(Error::WrongEngine));
    assert_eq!(
        engine.explain_at(a, snapshot.revision),
        Err(Error::WrongEngine)
    );
    assert_eq!(engine.explain(b)?, original);
    assert_eq!(engine.poll(&mut watch), None);
    assert!(other.poll(&mut watch).is_some());
    Ok(())
}
