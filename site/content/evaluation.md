# Is it worth using?

Take a decision you wish you’d revisited sooner. Find the first document that could have changed your mind. How long was the gap between receiving it and acting on it?

## Replay a week of work

Pick a small collection of real notes. Include a decision you reversed, one you kept for a different reason and one that nearby news never affected. Keep the outcomes out of sight while you reconstruct the original arguments.

1. Copy the sentence that records each decision. Keep a link to the original.
2. Underline the reasons you actually wrote down. Leave gaps where you would have to invent one in hindsight.
3. Link repeated assumptions once. Two memos can depend on the same contract clause even if they use different words.
4. Read later documents in order. Match each one to the observation it corrects, without naming the decisions you expect to change.
5. Compare the resulting review queue with what you found by searching the same notes.

If you have to tell the system which decisions to reopen at step four, you’ve given it the answer. Count the time spent finding the right observation. That’s part of the cost.

## What a useful result looks like

The [investment example](/docs/evaluation/#run-the-example) gives you a small control case. A fund passed on three fictional companies in March. In December a supplier cut its price. The analyst enters that change once.

| Memo | What the analyst learns | Action |
| --- | --- | --- |
| Lark | Low margins and expensive free trials both depended on the old price. | Reopen the discussion. |
| Mica | The price objection fell away. One customer still accounts for 82% of revenue. | Correct the memo. |
| Grove | The fund passed because of geography. | No interruption. |

Lark is the easy alert to recognize. Mica is a harder test. If you only track whether a decision flips, the analyst may repeat an obsolete reason at the next meeting.

## Keep score

For each alert, write down the earliest date the source was available, the date someone could have matched it and the action they would have taken. Record false alarms too. Compare the time spent capturing reasons and reviewing matches with the time saved finding and checking old decisions.

Inspect missed cases individually. A missing source calls for better coverage. A missed match calls for better identification. A wrong consequence calls for a closer look at the graph. Those are different investments.

The most persuasive result is an old decision you would have missed, found early enough to do something about it, with a reason you can verify in the original document.

## Run the example

From the repository root, run both histories.

```sh
mise run demo
mise run demo trial
```

The second run keeps the price and shortens Lark’s trial. Only one objection disappears. The margins still justify passing. Check whether your application would route that change to the right person.
