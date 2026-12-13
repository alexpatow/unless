use unless::{Cause, Engine, Error, Standing};

#[test]
fn two_arguments_share_one_critical_observation_and_produce_one_alert() -> Result<(), Error> {
    let mut e = Engine::new();
    let price = e.claim("Expensive");
    let card = e.support(price, "Rate card")?;
    let paid = e.claim("Long calls");
    let usage = e.support(paid, "Usage")?;
    let trial = e.claim("Long trial");
    let terms = e.support(trial, "Terms")?;
    let margin = e.claim("Low margin");
    e.support_if(margin, "Cost per call", &[price, paid])?;
    let acquisition = e.claim("High acquisition cost");
    e.support_if(acquisition, "Trial cost", &[price, trial])?;
    let pass = e.claim("Pass");
    e.support_if(pass, "Margin", &[margin])?;
    e.support_if(pass, "Acquisition", &[acquisition])?;

    let original = e.explain(pass)?;
    assert_eq!(original.grounds.len(), 2);
    assert_eq!(original.upstream.len(), 5);
    assert_eq!(e.dependents(price)?, [margin, acquisition, pass]);
    assert_eq!(e.critical_evidence(pass)?, [card]);
    let mut live = e.watch(pass, original.revision)?;
    assert_eq!(
        e.what_if_withdraw(pass, &[terms])?.standing,
        Standing::Supported
    );
    assert_eq!(
        e.what_if_withdraw(pass, &[terms, usage])?.standing,
        Standing::Unsupported
    );
    let preview = e.what_if_withdraw(pass, &[card])?;
    assert_eq!(preview.standing, Standing::Unsupported);
    assert_eq!(e.poll(&mut live), None);
    assert_eq!(e.revision(), original.revision);

    e.undercut(card, "December rate card", "Superseded")?;
    let event = e.poll(&mut live).unwrap();
    assert!(matches!(event.cause, Cause::Undercut { .. }));
    assert_eq!(event.reason, card);
    assert_eq!(event.path, [price, margin, pass]);
    assert_eq!(event.before, original);
    assert_eq!(event.after.grounds, preview.grounds);
    assert_eq!(event.after.upstream, preview.upstream);
    assert_eq!(e.poll(&mut live), None);
    assert!(e.critical_evidence(pass)?.is_empty());

    e.restore(card)?;
    let restored = e.poll(&mut live).unwrap();
    assert_eq!(restored.after.grounds, original.grounds);
    assert_eq!(restored.after.upstream, original.upstream);
    e.support(pass, "Independent reason")?;
    assert!(e.critical_evidence(pass)?.is_empty());
    assert_eq!(e.explain_at(pass, original.revision)?, original);
    let mut replay = e.watch(pass, original.revision)?;
    assert_eq!(e.poll(&mut replay), Some(event));
    assert_eq!(e.poll(&mut replay), Some(restored));
    Ok(())
}

#[test]
fn an_upstream_change_is_visible_even_when_the_top_argument_stays_active() -> Result<(), Error> {
    let mut e = Engine::new();
    let release = e.claim("Release");
    let passes = e.claim("Passes");
    let trial = e.support(passes, "Trial")?;
    e.support(passes, "Benchmark")?;
    let link = e.support_if(release, "Acceptance", &[passes])?;
    let mut watch = e.watch(release, e.revision())?;
    e.withdraw(trial)?;
    let change = e.poll(&mut watch).unwrap();
    assert_eq!(change.before.grounds, change.after.grounds);
    assert_eq!(change.after.grounds[0].id, link);
    assert!(change.grounds_changed());
    assert!(!change.standing_changed());
    assert_eq!(change.path, [passes, release]);
    assert_eq!(change.after.upstream.len(), 1);
    assert_eq!(change.after.upstream[0].source, "Benchmark");
    Ok(())
}

#[test]
fn a_contested_premise_stops_counting_until_the_objection_is_withdrawn() -> Result<(), Error> {
    let mut e = Engine::new();
    let release = e.claim("Release");
    let ok = e.claim("Meets target");
    let defect = e.claim("Defect reproduced");
    e.support(ok, "Trial")?;
    e.oppose_if(ok, "Defect", &[defect])?;
    e.support_if(release, "Passes", &[ok])?;
    let mut watch = e.watch(release, e.revision())?;
    let report = e.support(defect, "Test report")?;
    assert_eq!(e.explain(ok)?.standing, Standing::Contested);
    let blocked = e.poll(&mut watch).unwrap();
    assert_eq!(blocked.path, [defect, ok, release]);
    assert_eq!(blocked.after.standing, Standing::Unsupported);
    assert_eq!(
        e.what_if_withdraw(release, &[report])?.standing,
        Standing::Supported
    );
    e.withdraw(report)?;
    let resumed = e.poll(&mut watch).unwrap();
    assert_eq!(resumed.path, [defect, ok, release]);
    assert_eq!(resumed.after.standing, Standing::Supported);
    Ok(())
}

#[test]
fn a_watch_skips_inactive_branches_and_follows_new_dependencies() -> Result<(), Error> {
    let mut e = Engine::new();
    let target = e.claim("Target");
    let mut watch = e.watch(target, e.revision())?;
    let a = e.claim("A");
    let b = e.claim("B");
    let first = e.support(a, "One")?;
    let reason = e.support_if(target, "Both", &[b, a])?;
    let revision = e.revision();
    assert_eq!(e.support_if(target, "Both", &[a, b, a])?, reason);
    assert_eq!(e.revision(), revision);
    e.withdraw(first)?;
    e.restore(first)?;
    assert_eq!(e.poll(&mut watch), None);
    let last = e.support(b, "Two")?;
    let event = e.poll(&mut watch).unwrap();
    assert_eq!(event.reason, last);
    assert_eq!(event.before.standing, Standing::Unsupported);
    assert_eq!(event.after.standing, Standing::Supported);
    e.withdraw(reason)?;
    assert_eq!(e.poll(&mut watch).unwrap().reason, reason);
    e.withdraw(first)?;
    e.restore(reason)?;
    assert_eq!(e.poll(&mut watch), None);
    e.restore(first)?;
    assert_eq!(e.poll(&mut watch).unwrap().reason, first);
    Ok(())
}

#[test]
fn invalid_edges_leave_no_partial_history_or_reverse_links() -> Result<(), Error> {
    let mut e = Engine::new();
    let a = e.claim("A");
    let b = e.claim("B");
    let c = e.claim("C");
    let other = e.claim("Other");
    e.support_if(b, "A implies B", &[a])?;
    e.oppose_if(c, "B opposes C", &[b])?;
    let before = e.revision();
    assert_eq!(
        e.support_if(a, "Cycle", &[other, c]),
        Err(Error::Cycle {
            conclusion: a,
            premise: c
        })
    );
    assert_eq!(
        e.oppose_if(a, "Self", &[a]),
        Err(Error::Cycle {
            conclusion: a,
            premise: a
        })
    );
    let foreign = Engine::new().claim("Other");
    assert_eq!(
        e.support_if(a, "Invalid", &[other, foreign]),
        Err(Error::WrongEngine)
    );
    assert!(e.dependents(other)?.is_empty());
    assert_eq!(e.dependents(a)?, [b, c]);
    assert_eq!(e.revision(), before);
    Ok(())
}

#[test]
fn withdrawing_a_source_can_activate_an_alternative_argument() -> Result<(), Error> {
    let mut e = Engine::new();
    let cold = e.claim("Below freezing");
    let reading = e.support(cold, "Sensor")?;
    let open = e.claim("Road open");
    e.support(open, "Road bulletin")?;
    e.oppose_if(open, "Icy", &[cold])?;
    let trip = e.claim("Can travel");
    e.support_if(trip, "Ice route", &[cold])?;
    e.support_if(trip, "Road", &[open])?;
    assert!(e.critical_evidence(trip)?.is_empty());
    assert_eq!(
        e.what_if_withdraw(trip, &[reading])?.grounds[0].source,
        "Road"
    );
    Ok(())
}
