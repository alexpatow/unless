use unless::{Engine, Error, Standing};

fn main() -> Result<(), Error> {
    let mut engine = Engine::new();
    let pickup = engine.claim("Getting a cab in San Francisco is unreliable");
    let store = engine.claim("Riders can install a third-party iPhone app");
    let gps = engine.claim("An iPhone can locate a rider by GPS");
    let pilot = engine.claim("Test an iPhone car service in San Francisco");
    engine.support_if(
        pilot,
        "A pickup problem and a way to address it",
        &[pickup, store, gps],
    )?;
    engine.support(pickup, "SF Taxi Availability Study · 2005")?;

    // July 2008
    engine.support(store, "Apple · App Store downloads")?;
    let before = engine.explain(pilot)?;
    assert_eq!(before.standing, Standing::Unsupported);
    let location = engine.support(gps, "Apple · iPhone 3G specifications")?;
    let after = engine.explain(pilot)?;
    assert_eq!(after.standing, Standing::Supported);
    println!("Test the service     {:?}", after.standing);

    // What does the pilot still need to prove?
    let repeat = engine.claim("Riders will keep paying a premium for pickup");
    let expand = engine.claim("Expand the premium service");
    engine.support_if(expand, "A viable pilot and repeat demand", &[pilot, repeat])?;
    assert_eq!(engine.explain(expand)?.standing, Standing::Unsupported);
    println!(
        "Expand the service   {:?}",
        engine.explain(expand)?.standing
    );

    // Is GPS essential to this version of the idea?
    let preview = engine.what_if_withdraw(pilot, &[location])?;
    assert_eq!(preview.standing, Standing::Unsupported);
    println!("Pilot without GPS    {:?}", preview.standing);
    assert_eq!(engine.explain(pilot)?.standing, Standing::Supported);
    Ok(())
}
