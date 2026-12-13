# Try a change

You can test a different interpretation of the evidence before committing to it. Every preview starts from the saved graph and leaves the revision untouched.

## What becomes possible?

> Suppose we accept this flight report. Which proposals gain support, and which are still waiting for something else?

Ask for `preview_edits` with the proposed observations and rules. The receipt separates decisions that change standing from decisions that gain or lose reasons. Use `explain` to inspect unresolved conditions on the saved graph. See the [Ingenuity example](/examples/ingenuity/).

## What could we lose?

> Which single observation could we least afford to lose? Now drop both reports that used the same sample.

Use `critical_evidence` to identify individual points of failure. Then pass several reason keys together to `what_if_withdraw`. Inspect the `lost` and `gained` keys. Removing an objection can bring a previously blocked argument back into play.

An empty list of critical observations can mean two different things. Check `has_support` to distinguish a claim with alternatives from a claim that has no active support.

## What do we keep?

If the preview looks right, ask the agent to repeat the accepted edits through `apply_edits` with the original starting revision and a fresh request ID. If someone has edited the graph, [review the difference](/docs/errors/) before trying again.
