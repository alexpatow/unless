# Storage and replay

A decision made in January needs to be explainable in April, even if the application has restarted. Keep a durable account of what the application accepted and in what order.

## Use the SQLite store

The `unless-sqlite` crate wraps the engine. Open a file with `Store::open`, submit a batch with `apply` and read the graph with `snapshot`. Each accepted edit gets a revision. The whole batch commits together, and watches can still see the intermediate revisions on replay.

A fresh process rebuilds the graph from the log. Subsequent reads pick up new edits from other connections. Keep your last processed revision separately so you can resume after a restart. The [MCP server](/docs/mcp/) uses this same store.

## Save the inputs

Give every claim and reason a stable key in your application. Map those keys to Rust handles when you construct the graph. Use a new source key for a new version of a report. Retain the version the reviewer actually read.

Here is one way to record the review in the [Netflix reconstruction](/examples/netflix/). The fields belong to the application. You can use the same records you already use to audit edits.

```json
{
  "sequence": 83,
  "operation": "undercut",
  "reason": "netflix/q1-2022/guidance",
  "source": "netflix/q1-2022/results",
  "rationale": "Actuals supersede guidance",
  "reviewer": "analyst/4"
}
```

Keep the original graph definitions too. A list of observations alone can’t recover which arguments the analyst accepted. Save each decision with its claim key, the last included sequence and the policy used to interpret it.

## Rebuild after a restart

1. Load a consistent prefix of the accepted edits into a new engine. Create claims before any reasons that reference them.
2. As each edit succeeds, map its application keys to the returned handles. Associate its sequence with the resulting revision. Several sequences can share a revision when a write changes nothing.
3. At a saved decision boundary, use the mapped claim and revision to read its explanation. At a consumer checkpoint, recreate the watch from that position.
4. Replay later changes in order. Catch up with live writes before handing the new engine to readers.

Keep review decisions in the log. Re-running an extractor on the latest document during recovery can change the past. When an edit fails, stop at the last consistent sequence and surface the error.

## Deliver alerts safely

A watch is a reading position in memory. An application that sends notifications needs its own record of delivery. Use the consumer, decision key and sequence of the change as a deduplication key. If a single input produces several writes, give each write an ordered position.

One option is to save the outgoing alert and advance the checkpoint in a single database transaction. A worker can retry delivery with the same key. If the process stops after polling and before committing, reconstruct the watch from the last saved checkpoint.

For a quiet decision, advance the checkpoint after draining all changes through a known boundary. Keep the decision’s original revision separate. The reader can be caught up to April and still ask what the analyst knew in January.

## Separate two clocks

Netflix’s first quarter ended in March. The company reported the result on April 19. A reviewer opening the January memo might want two different answers.

| Question | Answer |
| --- | --- |
| What did the analyst expect in January? | The saved revision shows the forecast. |
| What happened during the quarter? | The April report supplies the result for that period. |

Record the period on the observation and the order of receipt in the log. Backdating the April report to the end of March would make the analyst appear to know the result before publication.

## Test recovery

Stop after a correction, before the next notification. Rebuild and compare the old and new explanations using application keys, including the sources and sides of every active argument. Replay the pending changes twice. A recipient should see one alert, and the original decision should still open with its original evidence.
