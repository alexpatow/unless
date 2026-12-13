use unless::{Engine, Error, Standing};

fn main() -> Result<(), Error> {
    let mut engine = Engine::new();
    let particle = engine.claim("A new particle near 125–126 GeV");
    let mut watch = engine.watch(particle, engine.revision())?;

    // ATLAS
    let atlas = engine.support(particle, "ATLAS · arXiv:1207.7214")?;
    let first = engine.poll(&mut watch).unwrap();
    assert!(first.standing_changed());
    assert_eq!(first.after.standing, Standing::Supported);
    assert_eq!(engine.critical_evidence(particle)?, [atlas]);

    // CMS
    engine.support(particle, "CMS · arXiv:1207.7235")?;
    let second = engine.poll(&mut watch).unwrap();
    assert!(second.grounds_changed());
    assert!(!second.standing_changed());
    assert!(engine.critical_evidence(particle)?.is_empty());
    for event in [first, second] {
        let view = event.after;
        println!("{:?}  Sources: {}", view.standing, view.grounds.len());
    }
    Ok(())
}
