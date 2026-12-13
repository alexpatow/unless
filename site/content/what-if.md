# What if?

You can inspect a decision before new evidence arrives. Ask which observations would take all its support with them if they disappeared.

## Find a shared assumption

Imagine two studies that both support a finding. Each study has its own analysis, but both use the same dataset. Three observations matter. Only one can remove both arguments by itself.

```rust
use unless::{Engine, Error, Standing};

fn main() -> Result<(), Error> {
    let mut e = Engine::new();
    let data = e.claim("The sample is eligible");
    let a = e.claim("Analysis A holds");
    let b = e.claim("Analysis B holds");
    let finding = e.claim("The effect appears in the sample");

    let sample = e.support(data, "Sample audit")?;
    let first = e.support(a, "Paper A")?;
    let second = e.support(b, "Paper B")?;
    e.support_if(finding, "Study A", &[data, a])?;
    e.support_if(finding, "Study B", &[data, b])?;

    assert_eq!(e.critical_evidence(finding)?, [sample]);
    let preview = e.what_if_withdraw(finding, &[first, second])?;
    assert_eq!(preview.standing, Standing::Unsupported);
    assert_eq!(e.explain(finding)?.standing, Standing::Supported);
    Ok(())
}
```

## Test the whole argument

`critical_evidence` tries withdrawing individual supporting observations. Re-evaluating the whole argument matters because removing one observation can also clear an objection to a different argument.

An empty list can mean there are several independent reasons. It can also mean there is no support to lose. Read the explanation alongside it.

## Try a combination

Pass several reason IDs to `what_if_withdraw` to test a specific combination. A preview uses the live revision and leaves the history and every watch alone.

The distinction between losing support and proving a claim false matters here. Without the dataset the studies lose their force. A separate observation is needed to argue against the finding.
