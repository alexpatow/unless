# Claims and reasons

A claim says what you think is true. A reason says why. Keeping their identities separate lets you question an inference without discarding the evidence behind it.

## Scope the claim

“Netflix added at least 2.5 million paid memberships in Q1 2022” is a claim you can revisit. A reported result changes the evidence. Asking about Q2 changes the proposition. [Follow the forecast](/examples/netflix/).

Two calls to `claim` create distinct identities, even if the wording matches. Keep the handle if two arguments refer to the same proposition.

## Give the inference an identity

Use `support` or `oppose` for direct observations. The source string identifies a particular observation or version. Repeating it on the same side of the same claim returns the original reason.

The returned `ReasonId` identifies this use of the source. Call `undercut` when a reviewer accepts an objection to the inference. The same source can remain useful elsewhere. [A stage photograph](/docs/origins/) shows why that distinction matters.

## Combine arguments

One conditional argument requires every listed premise. Separate arguments are alternatives. In this example a price and a usage estimate are both needed for the margin argument. A separate concentration risk can sustain the conclusion on its own.

```rust
use unless::{Engine, Error, Standing};

fn main() -> Result<(), Error> {
    let mut e = Engine::new();
    let rate = e.claim("Calls cost at least 4¢ per minute");
    let usage = e.claim("The $12 plan averages 200 minutes");
    let pass = e.claim("Pass on the investment");
    let sheet = e.support(rate, "March rate card")?;
    e.support(usage, "March usage report")?;
    e.support_if(pass, "Margins below 50%", &[rate, usage])?;
    e.support(pass, "One customer accounts for 82% of revenue")?;

    let preview = e.what_if_withdraw(pass, &[sheet])?;
    assert_eq!(preview.standing, Standing::Supported);
    assert_eq!(preview.grounds.len(), 1);
    Ok(())
}
```

Reuse the same rate claim wherever that price matters. Giving two separate claims the same source text does not link them.

## Read the standing

| Active reasons | Standing |
| --- | --- |
| Only for | Supported |
| Only against | Refuted |
| Both for and against | Contested |
| Neither | Unsupported |

A conditional argument counts only when each premise is supported. A contested premise suspends it. Resolving the conflict can bring it back. A dependency that would create a cycle fails before the engine records it.

An unsupported prediction might still come true. Its recorded reasons have run out.
