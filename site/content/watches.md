# What changed?

When a second experiment sees the same particle, should your agent interrupt you? It depends on what you asked it to track.

## Two kinds of change

| Question | Signal |
| --- | --- |
| Can we act now? | A transition into Supported |
| Should we reopen the decision? | A transition out of Supported |
| Did the reasons change? | Direct or upstream evidence changed, even if the answer held |

An edit receipt puts transitions in `changed` and other changes to the evidence in `grounds_only`. When a claim first appears, its previous standing is null.

If you care about the finding, the first CERN observation is enough. If you’re waiting for independent corroboration, record a separate claim that requires both experiments. The second observation changes that claim’s standing. [Try the CERN example](/examples/cern/).

## Pick up where you left off

> Review changes since the revision in my note. Start with decisions that changed. Then tell me which ones now depend on a single source.

For a whole workspace, start with `review_decisions` and `since`. Add `mine: true` to see your own decisions. A colleague’s change to a shared fact can surface here even when your decision held.

For one claim use `changes_since` with a claim key and `after`. For a first review, use `from_creation: true`. Follow `next_revision` until `has_more` is false. Keep the workspace ID and final cursor with your note.

Each event shows one example path and the affected branches. Ask for `audit: true` to inspect both snapshots and the edit. The agent can check `critical_evidence` at each revision to find a new single point of failure.

## Who starts the review?

The server answers when a client asks. To run a recurring check, schedule the request in your agent or another host. Keep a cursor for each claim you follow. Unless itself does not send notifications.
