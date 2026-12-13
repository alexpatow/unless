use unless::{Engine, Error, Standing};

fn main() -> Result<(), Error> {
    let mut engine = Engine::new();
    let signal = engine.claim("Excess B-mode power was measured");
    let waves = engine.claim("The excess points to primordial waves");
    engine.support(signal, "BICEP2 · 2014 measurements")?;
    let inference = engine.support_if(waves, "Initial dust models", &[signal])?;
    let mut watch = engine.watch(waves, engine.revision())?;

    // Try removing the inference
    let preview = engine.what_if_withdraw(waves, &[inference])?;
    assert_eq!(preview.standing, Standing::Unsupported);
    assert_eq!(engine.explain(waves)?.standing, Standing::Supported);
    assert!(engine.poll(&mut watch).is_none());

    // Joint analysis, 2015
    engine.undercut(
        inference,
        "BICEP2, Keck and Planck",
        "Dust can explain the excess",
    )?;
    let change = engine.poll(&mut watch).unwrap();
    let observation = engine.explain(signal)?;
    assert_eq!(observation.standing, Standing::Supported);
    assert_eq!(change.after.standing, Standing::Unsupported);
    println!("Measurement     {:?}", observation.standing);
    println!("Interpretation  {:?}", change.after.standing);
    Ok(())
}
