# Errors and retries

A claim with no evidence has a valid answer. A query with the wrong handle has failed. Keep those outcomes separate in the application.

## Handle failures

| Rust error | What to check |
| --- | --- |
| `WrongEngine` | A handle belongs to another engine. Look up the application key in the active instance. |
| `WrongClaim` | A preview includes a reason outside the requested claim and its upstream graph. Check the target. |
| `BeforeClaim` | The requested revision predates the claim. Show that the claim had yet to be recorded. |
| `InactiveReason` | A new objection targets a reason that has already been withdrawn or undercut. Review the existing edit. |
| `Cycle` | The proposed premise depends on the conclusion, or is the conclusion itself. Inspect the returned claim IDs. |

`poll` returns an option. It returns `None` both when caught up and when given another engine’s watch. Keep a cursor with the engine that created it. A silent poll cannot validate the pairing.

## Retry the same input

A reason’s identity combines the conclusion, side, source or rationale, and set of premises. Reordering or repeating a premise leaves the identity unchanged. A new call to `claim` always creates a distinct proposition, even for identical text.

Repeatedly adding the same reason returns its original ID, including after withdrawal. Use `restore` to enable it again. A repeated withdrawal or restoration that already has the desired state leaves the revision unchanged. An identical undercut can be retried while it remains the latest edit on that reason.

```rust
use unless::{Engine, Error, Standing};

fn main() -> Result<(), Error> {
    let mut e = Engine::new();
    let claim = e.claim("The branch met its target");
    let source = e.support(claim, "counter/v1")?;
    e.withdraw(source)?;
    let saved = e.revision();

    assert_eq!(e.support(claim, "counter/v1")?, source);
    assert_eq!(e.revision(), saved);
    assert_eq!(e.explain(claim)?.standing, Standing::Unsupported);

    e.restore(source)?;
    assert_eq!(e.explain(claim)?.standing, Standing::Supported);
    Ok(())
}
```

Deduplicate incoming events before applying them out of order. An old withdrawal delivered again after a restoration would withdraw the reason a second time.

## Diagnose a missing alert

First read the watched claim at the starting revision and at the end of the interval. Check whether the original reason appears in either explanation. A dependency can exist behind an argument whose other premise is missing.

Next check the identity of the edited claim. Two identical labels can refer to different handles. Use `dependents` to confirm that the watched claim is reachable.

Finally create a fresh watch from the original revision and drain it. A correction followed by a restoration may leave the two endpoints looking identical. Replay shows the intervening changes.
