//! One shared requirement, three proposals for field trials.
//! The website replays the tab-separated snapshots printed by this example.
use unless::{ClaimId, Engine, Error, ReasonId, Standing};

struct Project {
    trial: ClaimId,
    requirements: [ClaimId; 3],
}

fn project(engine: &mut Engine, name: &str, requirements: [ClaimId; 3]) -> Result<Project, Error> {
    let trial = engine.claim(name);
    engine.support_if(trial, "Ready for review", &requirements)?;
    Ok(Project {
        trial,
        requirements,
    })
}

// The application checks that a report answers the original question.
fn qualifies(milliwatts: u32, same_workload: bool, accuracy_met: bool) -> bool {
    same_workload && accuracy_met && milliwatts <= 50
}

fn main() -> Result<(), Error> {
    let mut engine = Engine::new();
    let power = engine.claim("Run the audio workload at target accuracy within 50 mW");
    let hydrophone = engine.claim("Hydrophone picks up whale calls");
    let whales = engine.claim("Whale detector identifies the calls");
    let birds = engine.claim("Bird detector identifies the calls");
    let seal = engine.claim("Housing keeps out rain");
    let ice = engine.claim("Sensor records ice movement");
    let cold = engine.claim("Recorder works in the cold");
    for (claim, source) in [
        (hydrophone, "Tank test"),
        (whales, "Whale recordings"),
        (birds, "Bird recordings"),
        (seal, "Rain test"),
        (ice, "Sensor calibration"),
    ] {
        engine.support(claim, source)?;
    }
    let projects = [
        project(&mut engine, "Offshore buoy", [hydrophone, whales, power])?,
        project(&mut engine, "Forest recorder", [birds, seal, power])?,
        project(&mut engine, "Glacier monitor", [ice, cold, power])?,
    ];
    let buoy = projects[0].trial;
    let original = engine.explain(buoy)?;
    let glacier = projects[2].trial;
    let mut glacier_watch = engine.watch(glacier, original.revision)?;
    let mut watch = engine.watch(buoy, original.revision)?;
    // Neither the old 120 mW result nor a product announcement qualifies.
    assert!(!qualifies(120, true, true));
    assert!(!qualifies(38, false, true));
    assert!(!qualifies(38, true, false));
    assert!(qualifies(50, true, true));
    assert!(!qualifies(51, true, true));
    assert!(engine.poll(&mut watch).is_none());
    snapshot(&engine, &projects, "original", &[], [2, 2, 1])?;

    assert!(qualifies(38, true, true));
    let chip = engine.support(power, "Hearing aid chip · 38 mW")?;
    let first = engine.poll(&mut watch).unwrap();
    assert!(first.standing_changed());
    assert_eq!(first.path, [power, buoy]);
    snapshot(&engine, &projects, "chip", &[], [3, 3, 2])?;
    snapshot(&engine, &projects, "without-chip", &[chip], [2, 2, 1])?;
    assert_eq!(engine.revision(), first.after.revision);

    // Independent evidence changes the grounds without another readiness alert.
    assert!(qualifies(46, true, true));
    engine.support(power, "Original hardware with new firmware · 46 mW")?;
    let second = engine.poll(&mut watch).unwrap();
    assert!(second.grounds_changed());
    assert!(!second.standing_changed());
    snapshot(&engine, &projects, "both", &[], [3, 3, 2])?;

    engine.withdraw(chip)?;
    let correction = engine.poll(&mut watch).unwrap();
    assert!(!correction.standing_changed());
    assert_eq!(correction.after.standing, Standing::Supported);
    snapshot(&engine, &projects, "firmware", &[], [3, 3, 2])?;

    engine.support(cold, "Cold chamber test")?;
    assert!(engine.poll(&mut watch).is_none());
    let last = engine.poll(&mut glacier_watch).unwrap();
    assert_eq!(last.path, [cold, glacier]);
    assert!(last.standing_changed());
    snapshot(&engine, &projects, "cold", &[], [3, 3, 3])?;
    assert_eq!(engine.explain_at(buoy, original.revision)?, original);
    Ok(())
}

fn snapshot(
    engine: &Engine,
    projects: &[Project; 3],
    stage: &str,
    excluded: &[ReasonId],
    expected: [usize; 3],
) -> Result<(), Error> {
    for (project, count) in projects.iter().zip(expected) {
        let trial = engine.what_if_withdraw(project.trial, excluded)?;
        let mut supported = 0;
        for claim in project.requirements {
            let removed: Vec<_> = excluded
                .iter()
                .copied()
                .filter(|r| r.claim() == claim)
                .collect();
            let view = engine.what_if_withdraw(claim, &removed)?;
            supported += usize::from(view.standing == Standing::Supported);
            let sources = view
                .grounds
                .iter()
                .map(|g| g.source.as_str())
                .collect::<Vec<_>>();
            println!(
                "{stage}\t{}\t{:?}\t{}\t{}",
                engine.claim_text(project.trial)?,
                trial.standing,
                engine.claim_text(claim)?,
                sources.join("\t")
            );
        }
        assert_eq!(supported, count);
        assert_eq!(trial.standing == Standing::Supported, supported == 3);
    }
    Ok(())
}
