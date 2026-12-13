# Workspaces

In October 2010 [Uber reported a record week](https://www.uber.com/us/en/newsroom/ubers-broadening-horizons/). Some customers opened the app and saw no cars.

Ada wants to invest. People are trying to buy more rides than Uber can supply. Ravi wants to wait. If a car might never turn up, will riders keep trying?

They agree on what happened. They disagree on what to do. In Unless they can share the observation and record a decision each.

## Try it at the committee

Run these commands from [the repository](https://github.com/alexpatow/unless) with mise installed.

```sh
mise install
mise run playground
```

Open `http://127.0.0.1:4747/`. The operating reports are historical. The analysts and their decisions are fictional. Three MCP clients use a fresh local database. Stop the playground with Ctrl+C and start again to reset it.

1. **As Ada**, preview withdrawing October’s report. Her case for investing loses its only support. She now has an open question. Save the withdrawal.
2. **As Ravi**, review what changed. He lost a reason too. [September’s report](https://www.uber.com/us/en/newsroom/uber-means-business/) about covering busy nights is enough for him to wait.
3. **As Lea**, search for Uber. She can read both decisions and her own private note. The mobility team’s research and her colleagues’ personal notes stay out of her results.

Return to Ada and restore October. Both decisions recover their original reasons. The withdrawal still appears in the review history. Explore the [rest of the Uber case](/examples/uber/) to see what the analysts could learn later.

## Choose who can see the work

Ask your assistant to run `list_workspaces`. Each workspace has its own claims, sources, decisions and revision history.

| Workspace | Who can see it through Unless? |
| --- | --- |
| Personal | You. This is the default place for edits. |
| Team | Members assigned to a research group. |
| Institution | Members assigned to the wider record, such as a committee. |

The server operator [assigns membership](/docs/integration/) separately for each shared workspace. Readers can inspect the whole history and run what-if questions. Editors can also add observations and decisions. Everyone in the workspace can see who recorded a source and when.

A search can find evidence across your workspaces. A rule can only use claims in its own workspace. To share a finding from a private note, review the exact text and source you want to disclose, then save them in the destination. The two records change independently.

## Keep the disagreement

> In the committee workspace, find the October report Ravi used. Record my own case for investing against that same evidence. Show me what you would save first.

Use `claim` for shared observations. Editors can add evidence for or against them. Use `decision` for a judgment and give each person’s decision its own key. Only its author can add reasons directly to a decision. Only the contributor of a reason can withdraw, undercut or restore it.

## Come back after a meeting

> Which of my decisions changed since our last review? Show me the first change, who made it and which conclusions still hold for different reasons.

In **Try an MCP call**, choose `review_decisions` and use the committee’s starting revision.

```json
{"workspace":"firm","since":9,"mine":true}
```

Remove `mine` to include the rest of the committee. Use `changes_since` for the full sequence behind one decision. Keep the workspace ID and the returned revision for your [next review](/docs/watches/).
