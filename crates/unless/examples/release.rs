//! Two independent checks, one shared test run, and a release that needs both features.
use unless::{ClaimId, Engine, Error, Standing};

fn main() -> Result<(), Error> {
    let mut engine = Engine::new();
    let tests = engine.claim("Automated tests passed on build 27");
    let order = engine.claim("A tester placed an order on build 27");
    let search = engine.claim("Search works");
    let checkout = engine.claim("Checkout works");
    let release = engine.claim("Ship build 27");

    let report = engine.support(tests, "Run #482")?;
    engine.support(order, "Order #104")?;
    engine.support_if(search, "Search suite", &[tests])?;
    engine.support_if(checkout, "Checkout suite", &[tests])?;
    engine.support_if(checkout, "Manual check", &[order])?;
    engine.support_if(release, "Both features work", &[search, checkout])?;

    let graph = [tests, order, search, checkout, release];
    let start = engine.revision();
    let mut watch = engine.watch(release, start)?;
    snapshot(&engine, &graph)?;

    engine.undercut(report, "Build log", "Run #482 tested build 26")?;
    let change = engine.poll(&mut watch).unwrap();
    assert_eq!(change.after.standing, Standing::Unsupported);
    assert_eq!(engine.explain(checkout)?.standing, Standing::Supported);
    assert_eq!(engine.explain(search)?.standing, Standing::Unsupported);
    snapshot(&engine, &graph)?;

    engine.support(tests, "Run #483")?;
    let restored = engine.poll(&mut watch).unwrap();
    assert_eq!(restored.after.standing, Standing::Supported);
    assert_eq!(engine.explain_at(release, start)?, change.before);
    snapshot(&engine, &graph)
}

// Emit each claim with the premises that actually support it at this revision.
fn snapshot(engine: &Engine, graph: &[ClaimId]) -> Result<(), Error> {
    for &claim in graph {
        let view = engine.explain(claim)?;
        print!("{}\t{:?}", engine.claim_text(claim)?, view.standing);
        for ground in view.grounds {
            if ground.premises.is_empty() {
                print!("\t{}", ground.source);
            }
            for premise in ground.premises {
                print!("\t{}", engine.claim_text(premise)?);
            }
        }
        println!();
    }
    println!();
    Ok(())
}
