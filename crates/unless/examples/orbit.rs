use unless::{Engine, Error, Standing};

fn main() -> Result<(), Error> {
    let mut engine = Engine::new();
    let compute = engine.claim("High-performance computing has worked in orbit");
    engine.support(compute, "NASA · Spaceborne Computer-1 on the ISS")?;

    // A bench result is enough to propose a flight test.
    let link = engine.claim("An optical link worked on the bench");
    engine.support(link, "Project Suncatcher · 800 Gbps each way")?;
    let test = engine.claim("Test distributed computing between satellites");
    engine.support_if(test, "Two precedents for a flight test", &[compute, link])?;
    assert_eq!(engine.explain(test)?.standing, Standing::Supported);

    // An analyst accepts a launch price scenario for planning.
    let cheap = engine.claim("Launch prices fall below $200/kg by the mid-2030s");
    let forecast = engine.support(cheap, "Google · sustained learning scenario")?;
    let study = engine.claim("Pursue the low-cost orbital computing case");
    engine.support_if(study, "Technical case and launch price", &[test, cheap])?;
    assert_eq!(engine.explain(study)?.standing, Standing::Supported);

    // Stress the price assumption without editing the record.
    assert_eq!(engine.dependents(cheap)?, [study]);
    let preview = engine.what_if_withdraw(study, &[forecast])?;
    assert_eq!(preview.standing, Standing::Unsupported);
    println!("Flight test   {:?}", engine.explain(test)?.standing);
    println!("Cost case     {:?}", preview.standing);
    assert_eq!(engine.explain(study)?.standing, Standing::Supported);
    Ok(())
}
