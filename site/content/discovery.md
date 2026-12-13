# Finding connections

The question that makes a finding valuable may arrive long after you saved it. Start with what’s in the archive and give your assistant room to follow a clue before you ask it to propose a decision.

## Extract figures from a report

Give the report to your assistant in the conversation. Unless can store the observations the assistant extracts. It does not open attachments or read a file from a URL on its own.

> Pull out the pickup times. For each number show the city, dates, units, definition, source link and page or section. Flag anything you inferred. Check for an existing claim before proposing edits.

For example, [Uber’s comparison of three Septembers](https://www.uber.com/us/en/blog/three-septembers-of-uberx-in-new-york-city/) reports that average pickup time in New York fell from 6.6 minutes in September 2012 to 3.8 minutes in September 2014. That gives you a comparison for one product in one city. It says nothing directly about waits in San Francisco.

Keep the dates, units and population in the claim text. Put the link and locator in the reason’s `source`. Keep the original document somewhere you can retrieve it. Several figures from one table still share a source.

## Look for a claim you haven’t made yet

You can start with the records alone. Give your assistant a boundary so it can tell you what it covered.

> Review the ride reports we had by October 2014. Look for two or more observations that support a claim we haven’t recorded. For each candidate, show the sources, the step you inferred and one check that could prove you wrong. Flag contradictions. Leave the graph untouched.

In the [Uber notebook](/examples/uber/), the San Francisco report describes customers using cheaper cars for everyday trips. The New York report breaks down the driver’s hour. Read together, the reports suggest a question neither city answers on its own.

**Could more frequent short trips make lower fares sustainable by reducing unpaid time between rides?**

That is a hypothesis worth testing. Ask for the same figures in one city, before and after the fare change. If drivers spent just as long waiting between trips, look for a different explanation. Two charts in the same company post still count as one source.

## Ask a different question

Start another conversation with the same server.

> We’re considering a lower fare. What evidence do we already have that drivers could still earn as much per hour? Look for time spent waiting, picking up and carrying passengers. Show me gaps and corrections before you propose a conclusion.

Start with `search` to look across your [workspaces](/docs/workspaces/). For a deeper pass, choose one workspace and page through `list_claims`. Carry its ID into `explain`. A pickup-time comparison might lead to a breakdown of the driver’s hour. Look for an independent record of expenses, incentives and earnings before drawing conclusions about take-home pay.

`dependents` tells you where you already used a claim. A new connection can emerge from reading two records that have never been linked. The assistant makes that judgment. Text matches alone cannot establish that two figures refer to the same population.

## Decide what to keep

Ask for a sentence explaining why the records belong together. If you accept the connection, reuse their existing keys. The agent can add a conditional reason to a new or existing claim with `preview_edits`. Review the effect, then decide whether to save it.

When a relationship is ambiguous, `draft_conditions` can ask whether every condition is necessary or any one is enough. An MCP form can collect your choice. If your client lacks forms, the assistant can ask in chat.

## When the search falls short

Search matches words in recorded material. For a broad review, call `list_claims` with `{}`. Pass `next_after` as `after` until it returns null. Check the revision on each page. If it changes, repeat the review against a stable set. Use `explain` to check the sources and dates behind each candidate. Ask which records were reviewed and where the search stopped. An empty result means the search found no match. Try the original documents, different terms or a narrower question before treating the gap as meaningful.
