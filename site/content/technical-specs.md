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

One SQLite database stores one graph. Batches commit atomically. Each effective edit advances the revision. Repeating an identical definition leaves the revision alone. Corrections can disable a reason while preserving its historical use.

## Review limits

The server returns up to 50 claims in a list or impact page, 20 replay events per page and 20 search hits. Explanations include up to 50 blocker paths. Follow the remaining claim keys when a traversal is truncated. [MCP tools](/docs/mcp/) describes the cursors.

## Client and server

Use local stdio or OAuth-protected Streamable HTTP. Search and fetch need an HTTPS citation origin and are available over HTTP. The hosted transport accepts requests up to 1 MiB. The assistant supplies judgments, extraction and prose. The server stores claim text and source references, evaluates rules and returns structured results.
