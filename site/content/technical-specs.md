# How Unless evaluates claims

Unless evaluates the relationships you accept. The same saved graph and revision give the same result, even if you ask through a different assistant.

## Standing

A reason counts when it is enabled and all its premises are Supported. A direct observation has no premises. Each counted reason is either for or against its claim.

| Active reasons | Standing |
| --- | --- |
| For only | Supported |
| Against only | Refuted |
| Both | Contested |
| Neither | Unsupported |

A contested premise blocks any rule that requires it. Other independent reasons can still support the conclusion. There are no automatic weights for recency, source count or credibility. Cycles are rejected.

## Edit history

One SQLite database stores a separate graph for each [workspace](/docs/workspaces/). Keys, revisions and dependencies are local to a graph. Batches commit atomically. Each effective edit advances that graph’s revision. Repeating an identical definition leaves the revision alone. Corrections can disable a reason while preserving its historical use.

Each saved edit records the member ID, display name at the time and a UTC timestamp. A decision is a claim with an owner. Any editor can contribute to an ordinary claim. Only the decision owner can add reasons directly to a decision, and only a reason’s author can change its status.

## Review limits

The server returns up to 50 claims or decisions in a list or impact page, 20 replay events per page and 20 search hits. Explanations include up to 50 blocker paths. Follow the remaining claim keys when a traversal is truncated. [MCP tools](/docs/mcp/) describes the cursors.

## Client and server

Local stdio and OAuth-protected Streamable HTTP expose the same tools. Hosted citations use authenticated HTTPS links. Local citations use `unless://` URLs. Both resolve through `fetch`. The hosted transport accepts requests up to 1 MiB. The assistant supplies judgments, extraction and prose. The server stores claim text and source references, evaluates rules and returns structured results.
