# Integrating Unless

Start where your application already records a decision. Give the user a way to attach the reason they would want to hear about again.

## Add the crate

From a Cargo project beside your Unless checkout, run the following command. Adjust the path if you keep the library elsewhere.

```sh
cargo add --path ../unless/crates/unless
```

For an agent that needs to read and update decisions, see [Using the MCP server](/docs/mcp/).

## Capture one decision

Take [Ingenuity’s transition to a new mission](/examples/ingenuity/). A planning tool could record the announcement and watch the proposed transition. Ask what would still have to happen for that transition to go ahead.

> Has the helicopter reached the new airfield?

Save that as a separate claim. The announcement supports the plan. A flight report can establish that the helicopter arrived.

## Map records to the graph

| Your application keeps | Give Unless |
| --- | --- |
| Record ID, subject, period and exact wording | A claim handle you can reuse |
| Document version, page and quoted passage | A source key for a direct reason |
| Why the evidence applies | A reason with the claims it requires |
| Decision, reviewer and date | A conclusion to watch and a revision to read from |

Create a claim once per proposition. Reuse its handle in every argument that needs it. Make separate arguments when either would be enough on its own. Put premises together when you need all of them.

A useful check is to imagine correcting one line of a source. If that edit should affect five decisions, trace all five back to the same claim before you build an importer.

## Watch a decision in Rust

The plan and the relocation are separate requirements. Create both claims before recording the announcement. When the landing report arrives, record it once against the relocation. The watch follows the path to the decision.

{{example:ingenuity}}

Run `cargo run --example ingenuity` from the checkout. The April explanation stays available through `explain_at`. In a long-running application, keep the watch with its engine and drain it after each batch of edits.

## Handle an incoming correction

Sometimes an observation changes how you interpret an earlier one. In the [BICEP2 reconstruction](/examples/bicep2/), the joint analysis gives a reviewer reason to question the inference from a measured pattern to primordial waves.

Keep the reason handle when you call `support_if`. A reviewer can use it to preview the withdrawal and then challenge that particular inference. These lines come from the [complete program](/examples/bicep2/#run).

{{excerpt:bicep2:2}}

The measurement stays supported. The interpretation loses its justification. The next review can still show the evidence behind the earlier interpretation.

## Route the result

Look up the decision owner by the watched claim. Use the cause to show the correction, the path to explain why it matters and the earlier explanation to show what the reviewer relied on. Link back to sources the recipient is allowed to see.

- **Standing changed.** Send the interpretation back to the reviewer.
- **Only the reasons changed.** Refresh the evidence in the memo. A reviewer who follows sources may want this too.
- **No change.** Skip the notification.

The application owns the action. An approval can remain on file while its justification is under review.

## Place the engine

Keep the engine next to the code that accepts edits. One process can own the graph, apply reviewed changes in order and drain watches after each edit. A request handler can also read a snapshot and return the explanation directly.

If decisions must survive a restart, keep a durable record of those edits in your application. [Storage and replay](/docs/history/) describes how to reconstruct the graph and resume delivery. For a first program, see [Getting started](/docs/getting-started/).
