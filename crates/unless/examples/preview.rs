use unless::{Engine, Error, Standing};

fn main() -> Result<(), Error> {
    let mut engine = Engine::new();
    let target = engine.claim("Build 27 preserves required fields in at least 98 of 100 files");
    let trial = engine.support(target, "staging_trial")?;
    let before = engine.explain(target)?;

    let preview = engine.what_if_withdraw(target, &[trial])?;
    assert_eq!(preview.standing, Standing::Unsupported);
    assert_eq!(engine.explain(target)?, before);

    engine.withdraw(trial)?;
    assert_eq!(engine.explain(target)?.standing, preview.standing);
    assert_eq!(engine.explain_at(target, before.revision)?, before);
    Ok(())
}
