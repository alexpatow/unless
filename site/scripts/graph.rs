//! Evaluate every combination of sources for the homepage graph.
use unless::{Engine, Error, Standing};

fn main() -> Result<(), Error> {
    let mut engine = Engine::new();
    let first = engine.claim("First claim");
    let second = engine.claim("Second claim");
    let decision = engine.claim("Decision");
    let sources = [
        engine.support(first, "A")?,
        engine.support(first, "B")?,
        engine.support(second, "C")?,
    ];
    engine.support_if(decision, "Both claims hold", &[first, second])?;

    // Each bit selects a source to withdraw. The three columns report
    // support for the two claims and the decision, in graph order.
    for mask in 0..(1 << sources.len()) {
        let withdrawn = sources
            .iter()
            .enumerate()
            .filter(|(i, _)| mask & (1 << i) != 0)
            .map(|(_, id)| *id);
        for id in withdrawn.clone() {
            engine.withdraw(id)?;
        }
        let supported = |claim| -> Result<bool, Error> {
            Ok(engine.explain(claim)?.standing == Standing::Supported)
        };
        println!(
            "{:?}",
            [supported(first)?, supported(second)?, supported(decision)?]
        );
        for id in withdrawn {
            engine.restore(id)?;
        }
    }
    Ok(())
}
