use unless::{Cause, Engine, Error, Standing};

fn main() -> Result<(), Error> {
    let mut engine = Engine::new();
    let target = engine.claim("Build 27 preserves required fields in at least 98 of 100 files");
    let benchmark = engine.support(target, "vendor_benchmark")?;
    engine.support(target, "staging_trial")?;

    let before = engine.explain(target)?;
    let mut watch = engine.watch(target, before.revision)?;
    engine.undercut(
        benchmark,
        "benchmark_protocol_v2",
        "The benchmark excluded nested tables.",
    )?;

    let event = engine.poll(&mut watch).expect("one change");
    assert_eq!(event.reason, benchmark);
    assert_eq!(event.before, engine.explain_at(target, before.revision)?);
    let Cause::Undercut { source, rationale } = &event.cause else {
        panic!("expected the benchmark review");
    };
    assert_eq!(source, "benchmark_protocol_v2");
    assert_eq!(rationale, "The benchmark excluded nested tables.");
    assert!(event.grounds_changed());
    assert!(!event.standing_changed());
    assert_eq!(event.after.standing, Standing::Supported);
    println!("Still supported by {}", event.after.grounds[0].source);
    Ok(())
}
