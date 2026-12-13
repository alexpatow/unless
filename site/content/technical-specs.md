# Technical specifications

Unless evaluates a directed graph of claims inside a Rust process. A read answers what follows from the reasons accepted at one revision. A watch compares those answers over time.

## Runtime

| Property | Contract |
| --- | --- |
| Rust | Edition 2024, minimum Rust 1.98 |
| Core dependencies | Rust standard library |
| Optional crates | `unless-sqlite` stores an edit log. `unless-mcp` exposes the graph over [stdio or Streamable HTTP](/docs/mcp/). |
| Execution | Synchronous calls. The caller schedules reads, writes and polling. |
| Ownership | One engine owns its claims, reasons and revision history. Handles are local to that engine. |
| Concurrency | Writes take exclusive access. Reads take shared access. Polling mutates the caller’s cursor. |
| Storage | History lives in memory for the engine’s lifetime. The application controls [persistence and recovery](/docs/history/). |
| Input | Explicit observations and relationships. The application supplies source identity, permissions and interpretation. |

Use [Getting started](/docs/getting-started/) to add the crate. The [Rust API](/api/unless/struct.Engine.html) lists signatures and return types.

## Evaluation

Each reason points at a conclusion, takes a side and lists zero or more premises. An enabled reason with no premises counts directly. A conditional reason counts when every premise is supported. A second reason can support the same conclusion independently.

| For | Against | Standing |
| --- | --- | --- |
| Yes | No | Supported |
| No | Yes | Refuted |
| Yes | Yes | Contested |
| No | No | Unsupported |

Only a supported claim can satisfy a premise. Ten supporting reasons and one opposing reason produce a contested claim. Resolve a conflict by recording which arguments apply. Keep different reviewers’ assumptions in separate graphs or distinct scoped claims when their judgments differ.

The graph must be acyclic, including links on withdrawn arguments. Adding an edge that would close a cycle fails before the graph changes.

## Query guide

| Question | Operation |
| --- | --- |
| What holds, and why? | `explain` returns the standing, direct arguments and upstream grounds. |
| What did we know then? | `explain_at` uses the recorded revision. |
| What depends on this? | `dependents` follows downstream links, including dormant arguments. |
| Could one observation remove all support? | `critical_evidence` tests individual supporting observations. |
| What if these reasons went away together? | `what_if_withdraw` evaluates the specified set against the live revision. |
| What changed since a decision? | `watch` starts after the supplied revision. `poll` advances to the next change. |

A shared reason occurs once in an explanation, even when several paths use it. The immediate grounds appear in the order they were introduced. A change includes one shortest path from the edited claim to the watched claim. Inspect both explanations to see the other affected branches.

## Revisions and isolation

Creating a claim, adding a new reason or changing a reason’s enabled state advances the engine’s revision. A read, preview, rejected write or repeated no-op leaves it alone. Revisions order edits across the whole engine.

Each edit is visible individually. Replacing a source with two calls can expose an intermediate state to a watch, even if you wait until both calls finish before polling. When your product treats those edits as one review, compare the explanations at the two review boundaries for the user-facing summary. Preserve the individual edits for replay.

Cloning a watch forks its reading position. A poll can return an earlier change even if another edit has already restored the original standing. See [Watches and replay](/docs/watches/) for cursor behavior and [Errors and retries](/docs/errors/) for invalid inputs.

## Cost model

Size a workload by the shape of the graph and how often the evidence changes. A single price shared by thousands of memos has different costs from thousands of unrelated prices.

| Operation | Main work |
| --- | --- |
| Add a reason | Normalize premises, check existing reasons and check downstream links for cycles. |
| Record a change | Walk reachable dependents and append a reference to the edit for each affected claim, even with no watches. |
| Read an explanation | Visit the upstream graph, check each reason’s history at the revision and copy active grounds into the result. Shared claims evaluate once per read. |
| Poll a watch | Locate the cursor in the change history. Compare two evaluations per candidate until an explanation differs or the cursor catches up. |
| Find critical evidence | Evaluate the claim, then evaluate again for each candidate supporting observation. |

History grows with edits and the number of dependents they reach. Dropping a watch releases its cursor. The engine retains the underlying history for other readers and historical queries.

For a capacity test, replay your own updates. Measure memory after replay, write latency on the most widely shared observation, the time to drain a lagging consumer and the cost of a cold rebuild. Test ordinary reads separately from searches for critical evidence.
