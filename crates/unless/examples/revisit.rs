//! A fictional fund watches its reasons for passing on companies.
use unless::{Change, Engine, Error, Standing};

fn main() -> Result<(), Error> {
    let mut engine = Engine::new();
    let price = engine.claim("Transcription costs at least 4¢ per minute");
    let rate_card = engine.support(price, "March supplier rate card")?;

    let paid = engine.claim("Lark's $12 plan averages 200 minutes a month");
    engine.support(paid, "Lark paid usage report")?;
    let trial = engine.claim("Lark gives each trial 100 minutes");
    let terms = engine.support(trial, "Lark trial terms")?;

    let margin = engine.claim("Lark misses the 50% gross margin target");
    engine.support_if(
        margin,
        "At least $8 of a $12 plan goes to transcription",
        &[price, paid],
    )?;
    let acquisition = engine.claim("Lark exceeds the $3 trial budget");
    engine.support_if(
        acquisition,
        "A full trial costs at least $4",
        &[price, trial],
    )?;

    let lark = engine.claim("Pass on Lark");
    engine.support_if(lark, "Paid plans miss the 50% margin target", &[margin])?;
    engine.support_if(lark, "Free trials exceed the $3 budget", &[acquisition])?;

    let mica = engine.claim("Pass on Mica");
    let cap = engine.claim("Mica can spend at most 3¢ per minute on transcription");
    engine.support(cap, "Mica reseller agreement")?;
    engine.support_if(mica, "Transcription exceeds Mica's 3¢ limit", &[price, cap])?;
    engine.support(mica, "One customer accounts for 82% of revenue")?;

    let grove = engine.claim("Pass on Grove");
    engine.support(grove, "Outside the fund's geography")?;
    let memos = [lark, mica, grove];

    println!("MARCH   ·   {} archived decisions", memos.len());
    for memo in memos {
        let count = engine.explain(memo)?.grounds.len();
        println!(
            "  {}   ({count} {})",
            engine.claim_text(memo)?,
            if count == 1 { "reason" } else { "reasons" }
        );
        if count > 1 {
            for id in engine.critical_evidence(memo)? {
                println!("    Both depend on the {}.", engine.reason(id)?.source);
            }
        }
    }
    let march = engine.revision();

    // The host reviews a new observation and identifies the evidence it supersedes.
    // No decision IDs or instructions about which memos to reopen enter the write.
    let (old, source, news) = match std::env::args().nth(1).as_deref() {
        None | Some("price") => (
            rate_card,
            "December rate card",
            "The supplier cut transcription from 4¢ to 1¢ per minute.",
        ),
        Some("trial") => (
            terms,
            "December trial terms",
            "Lark cut its free trial from 100 minutes to 20.",
        ),
        _ => {
            eprintln!("Usage: mise run demo [price|trial]");
            std::process::exit(2);
        }
    };
    engine.undercut(old, source, news)?;
    println!("\nDECEMBER   ·   {news}");

    // Reconstruct the alerts from the archived revision, even without a live subscriber.
    let mut alerts = Vec::new();
    let dependents = engine.dependents(old.claim())?;
    for memo in memos {
        if !dependents.contains(&memo) {
            continue;
        }
        let mut watch = engine.watch(memo, march)?;
        if let Some(change) = engine.poll(&mut watch) {
            alerts.push(change);
            assert!(engine.poll(&mut watch).is_none());
        }
    }
    for alert in &alerts {
        print_alert(&engine, alert)?;
    }
    println!(
        "\n  {} of {} decisions affected.",
        alerts.len(),
        memos.len()
    );
    Ok(())
}

fn print_alert(engine: &Engine, change: &Change) -> Result<(), Error> {
    let action = match change.after.standing {
        Standing::Unsupported => "REOPEN",
        Standing::Supported => "UPDATE MEMO",
        Standing::Contested | Standing::Refuted => "REVIEW",
    };
    println!(
        "\n  {action}   ·   {}",
        engine.claim_text(change.after.claim)?
    );
    for ground in &change.before.grounds {
        let status = if change.after.grounds.contains(ground) {
            "Kept"
        } else {
            "Lost"
        };
        println!("    {status}    {}", ground.source);
    }
    if change.after.standing == Standing::Unsupported {
        println!("    No recorded reason for passing remains.");
    }
    Ok(())
}
