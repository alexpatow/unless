# Watches and replay

Watch the conclusion you care about. Unless follows the reasons upstream, including dependencies added after the watch began.

## Start with a snapshot

Read an explanation and keep its revision. A watch starts immediately after that revision. You can register it after a write and still receive the intervening change.

```rust
use unless::{Engine, Error};

fn main() -> Result<(), Error> {
    let mut e = Engine::new();
    let delivery = e.claim("The shipment arrived");
    let invoice = e.claim("Release payment");
    let scan = e.support(delivery, "Depot scan")?;
    e.support_if(invoice, "Pay on delivery", &[delivery])?;

    let before = e.explain(invoice)?;
    e.withdraw(scan)?;
    let mut watch = e.watch(invoice, before.revision)?;
    let event = e.poll(&mut watch).unwrap();
    assert_eq!(event.path, [delivery, invoice]);
    assert!(event.standing_changed());
    assert_eq!(e.explain_at(invoice, before.revision)?, before);
    assert!(e.poll(&mut watch).is_none());
    Ok(())
}
```

## Read an alert

- `reason` and `cause` identify the edit that set the change in motion.
- `path` traces one shortest route from the changed claim to the watched conclusion.
- `before` and `after` preserve both explanations. Their `grounds` are the immediate arguments and `upstream` contains the evidence behind them.

Use [`grounds_changed()`](/api/unless/struct.Change.html#method.grounds_changed) to detect changes in the reasons, including upstream evidence. Use [`standing_changed()`](/api/unless/struct.Change.html#method.standing_changed) to check whether the claim moved between standings. In the [CERN example](/examples/cern/), the second observation changes only the grounds.

Two arguments can fall away together because they share one premise. The subscriber gets one net change for that claim and revision. A change behind an inactive argument stays quiet if the explanation is unchanged.

## Resume later

Poll until you get `None`. New writes can make the same cursor readable again. To resume from an event, start another watch at `event.after.revision`. To repeat an interval, start at its original revision.

A revision belongs to the engine that produced it. Use the same engine for every handle. The host chooses how to checkpoint a decision and which changes deserve an action.
