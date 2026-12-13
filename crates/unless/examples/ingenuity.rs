use unless::{Engine, Error, Standing};

fn main() -> Result<(), Error> {
    let mut engine = Engine::new();
    let plan = engine.claim("Operations demonstration approved");
    let move_site = engine.claim("Ingenuity reached the new airfield");
    let ready = engine.claim("Begin the operations demonstration");
    engine.support_if(ready, "Plan and relocation", &[plan, move_site])?;

    // April 30, 2021
    engine.support(plan, "JPL · April 30 announcement")?;
    let before = engine.explain(ready)?;
    let mut watch = engine.watch(ready, before.revision)?;
    assert_eq!(before.standing, Standing::Unsupported);

    // May 7, 2021
    engine.support(move_site, "JPL · Flight 5 landing")?;
    let change = engine.poll(&mut watch).unwrap();
    assert_eq!(change.path, [move_site, ready]);
    assert_eq!(change.after.standing, Standing::Supported);
    assert_eq!(engine.explain_at(ready, before.revision)?, before);
    println!("April 30  {:?}", before.standing);
    println!("May 7     {:?}", change.after.standing);
    Ok(())
}
