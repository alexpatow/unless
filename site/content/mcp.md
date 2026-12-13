# MCP tools

Ask an agent which observations support a claim, check what would happen if you withdrew one, and save the revision for your next review. [Connect your client](/docs/getting-started/) first. The JSON examples below are tool arguments.

## Choose a workspace

Start with `list_workspaces`. It returns your identity, the default workspace and the ID, kind, role and revision of each workspace you can use. The server supplies the author of every edit.

Pass `workspace` on each call that works on a graph. Omitting it selects `personal`. Two tools work across graphs. `search` covers all your workspaces unless you narrow it to one, and `fetch` uses the workspace in the citation. Carry both `metadata.workspace` and `metadata.claim` into `explain`.

Use `{"op":"claim","key":"…","text":"…"}` for a shared proposition and `{"op":"decision","key":"…","text":"…"}` for a judgment you own. A decision works as a premise too. Two people can use the same text and different keys to [reach different conclusions](/docs/workspaces/).

## From a memo to a decision

Ask the agent to read the memo and pull out the decision, the conditions it depends on and the observations behind each condition. Keep a forecast separate from evidence that the forecast is coming true. Use `list_claims` to reuse existing propositions.

The [orbital computing case](/examples/orbit/) makes a judgment about what would justify a flight test. Suppose a memo lists two precedents. Would either one justify the test, or does the decision require both? Send the proposed conditions to `draft_conditions` before recording anything.

```json
{
  "decision": {"key":"test","text":"Test distributed computing between satellites"},
  "conditions": [
    {"key":"compute","text":"High-performance computing has worked in orbit"},
    {"key":"link","text":"An optical link worked on the bench"}
  ],
  "rule_key":"test.precedents",
  "rationale":"Two precedents for a flight test"
}
```

Reuse the exact key and wording of an existing claim or decision to make it a condition. The draft references it without changing its author.

If the memo settles the question, supply `mode` as `all` or `any`. Otherwise the tool asks through an MCP form on compatible clients. If it returns `needs_clarification`, ask the question in chat and pass the answer back as `mode`. Cancelling or declining ends the draft.

With `all`, the draft contains one rule with both premises. With `any`, it contains two independent rules. The orbital computing example uses `all`. To establish the premises, add the ISS experiment and the optical bench result as separate observations. For mixed conditions, draft separate rules with their own premise lists. Review the proposed edits, add sourced observations and use `preview_edits` to see the consequences. Only `apply_edits` writes to the graph.

## Record the CERN observations

On an empty graph, pass this batch to `preview_edits`. To save it after review, add a unique `request_id` and send it to `apply_edits`. It follows the [same reasoning as the CERN example](/examples/cern/).

```json
{
  "expected_revision": 0,
  "edits": [
    {"op": "claim", "key": "particle", "text": "A new particle near 125–126 GeV"},
    {"op": "reason", "key": "atlas", "claim": "particle", "side": "for", "source": "ATLAS · arXiv:1207.7214"},
    {"op": "reason", "key": "cms", "claim": "particle", "side": "for", "source": "CMS · arXiv:1207.7235"}
  ]
}
```

The three edits commit together. Ask `explain` for `{"claim":"particle","revision":2}` to recover the explanation with ATLAS alone. Then call `changes_since` with `{"claim":"particle","after":2}`. Adding CMS changed the grounds and left the standing intact.

Try `what_if_withdraw` with `{"claim":"particle","reasons":["atlas"]}`. CMS still supports the finding. Include both keys and the preview loses support. Neither preview writes to the database.

## Read a receipt

Both batch tools report `before`, `revision` and the revision after each edit in `revisions`. A preview’s new revision numbers are hypothetical. Use its `before` as `expected_revision` when saving. Shared workspaces require this field and an editor role.

- `changed` reports each claim’s previous and final standing. New claims have `from: null`.
- `grounds_only` lists claims whose standing held while their direct or upstream reasons changed.
- `affected_decisions` identifies the decision key, owner and before and after standing for every affected decision on this page, including those whose reasons alone changed.
- A batch can withdraw and restore the same source. Its net effect can be empty even though `changes_since` shows two events.

The first page covers up to 50 affected claims in key order. If `has_more` is true, call `impact` with the receipt’s `before`, `revision` and `next_after` as `after`. For previews, repeat the proposal with the same starting revision and `after`.

## Review a team’s decisions

Call `review_decisions` with `{"workspace":"firm","since":9,"mine":true}` to check your own decisions after revision 9. Omit `mine` to include colleagues. Omit `since` to list all decisions at the selected revision.

Results include new decisions and decisions whose standing or active evidence changed, even if a later edit reversed the change. For an existing decision, `first_change` identifies the operation, reason, editor, time, transition and one path from the evidence to the decision. Use `changes_since` for the rest. To continue a page, keep your filters, set `through` to the returned `revision` and pass `next_after` as `after`. Once `next_after` is null, keep `revision` for the next review.

## Retry a write

Choose a fresh `request_id` for each intended write, such as a UUID. The server keeps successful IDs and receipts per member and workspace. Retry a lost response with the same account, workspace, edits, order, expected revision and ID. The server returns the saved receipt even if the graph has moved on. Reusing an ID for different input returns `request_id_conflict`.

Stable keys deduplicate definitions. A sequence of withdrawals and restorations can repeat, so use a request ID for those too. A `revision_conflict` calls for a fresh read and review. Batch validation errors identify the zero-based `edit_index` and `edit_key`. The whole batch rolls back.

## Choose a tool

| Tool | When to use it |
| --- | --- |
| `list_workspaces` | Check your identity, access and the latest revision in each workspace. |
| `search` | Find up to 20 claims by key, text or active sources across accessible workspaces. |
| `fetch` | Retrieve the explanation at the cited revision using a search result ID. |
| `list_claims` | Search keys, text, active and inactive sources or correction rationale. Inspect matches and created_revision. Page with `after`. |
| `explain` | Trace blockers and inactive reasons at any revision. Shared blockers appear once. After 50 paths, follow truncated branches by key. |
| `dependents` | Find downstream claims, including those with dormant reasons. |
| `critical_evidence` | Find essential observations at a revision. An empty result explains whether the claim has support. |
| `what_if_withdraw` | See lost and gained reasons, standing changes and already inactive reasons. |
| `changes_since` | Use `after` or `from_creation: true`. Read 20 events at a time and continue with `next_revision`. |
| `review_decisions` | See whose decisions changed, or list decisions in one workspace. |
| `draft_conditions` | Turn proposed conditions into a reviewable rule or alternatives. |
| `preview_edits` | Test an ordered batch against a disposable copy of the graph. |
| `impact` | Compare two saved revisions or continue a receipt. |
| `apply_edits` | Submit an ordered batch. Pass `expected_revision` to reject a stale write. Required in shared workspaces. |

For full snapshots on replay and withdrawal previews, pass `audit: true`. On `explain`, this also includes active direct reasons alongside inactive ones. Each replay event includes one example path and the affected immediate branches.

Use `side` values `for` or `against`. Add a `premises` array of claim keys to a reason when every premise must hold. Use separate reasons for alternatives. A `withdraw` or `restore` edit takes a `reason` key. An `undercut` also takes a `source` and a `rationale`. Reusing a claim or reason key with a different definition rejects the batch.
