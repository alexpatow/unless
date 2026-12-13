use unless::{Engine, Error, Standing};

fn main() -> Result<(), Error> {
    let mut engine = Engine::new();
    let growth = engine.claim("Q1 2022 paid net additions reach 2.5 million");
    let target = 2_500_000;
    let guidance = engine.support(growth, "Netflix · January 20 guidance")?;
    let january = engine.explain(growth)?;
    let mut watch = engine.watch(growth, january.revision)?;

    // April 19, 2022
    let reported = -200_000;
    if reported < target {
        engine.oppose(growth, "Netflix · Q1 paid net additions")?;
    }
    let conflict = engine.poll(&mut watch).unwrap();
    assert_eq!(conflict.after.standing, Standing::Contested);

    // Review policy
    engine.undercut(guidance, "Q1 results", "Actuals supersede guidance")?;
    let review = engine.poll(&mut watch).unwrap();
    assert_eq!(review.after.standing, Standing::Refuted);
    assert_eq!(engine.explain_at(growth, january.revision)?, january);
    println!("Forecast     {:?}", january.standing);
    println!("Both inputs  {:?}", conflict.after.standing);
    println!("Reviewed     {:?}", review.after.standing);
    Ok(())
}
