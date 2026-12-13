# Using the MCP server

Ask an agent which observations support a claim, check what would happen if you withdrew one, and save the revision for your next review. One server owns one SQLite graph.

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

If the memo settles the question, supply `mode` as `all` or `any`. Otherwise the tool asks through an MCP form on compatible clients. If it returns `needs_clarification`, ask the question in chat and pass the answer back as `mode`. Cancelling or declining ends the draft.

With `all`, the draft contains one rule with both premises. With `any`, it contains two independent rules. The orbital computing example uses `all`. To establish the premises, add the ISS experiment and the optical bench result as separate observations. For mixed conditions, draft separate rules with their own premise lists. Review the proposed edits, add sourced observations and use `preview_edits` to see the consequences. Only `apply_edits` writes to the graph.

## Host it on Render

Create a single [Docker web service](https://render.com/docs/docker) on a paid plan. Set the Docker command to `/usr/local/bin/unless-mcp http` and the health check path to `/healthz`. Mount a [persistent disk](https://render.com/docs/disks) at `/data` for the SQLite file. Redeploys briefly interrupt service. Keep backups of the database.

### Choose the owner

Set `UNLESS_OWNER` to the provider and your numeric account ID. For GitHub, run `gh api user --jq .id` while signed in. For Google, use your OpenID Connect subject. Choose one provider for this graph.

| Setting | GitHub | Google |
| --- | --- | --- |
| Owner format | `github:1234` | `google:1234` |
| Provider console | [New OAuth app](https://github.com/settings/applications/new) | [Google Cloud credentials](https://console.cloud.google.com/apis/credentials) |
| Callback path | `/auth/github/callback` | `/auth/google/callback` |
| Client ID variable | `GITHUB_CLIENT_ID` | `GOOGLE_CLIENT_ID` |
| Client secret variable | `GITHUB_CLIENT_SECRET` | `GOOGLE_CLIENT_SECRET` |

1. Connect the repository to Render and set the owner. Unless uses Render’s hostname. For a custom domain, set `UNLESS_HOST` to the hostname alone.
2. In your provider console, register the application. Use your HTTPS origin followed by the callback path, such as `https://your-service.onrender.com/auth/github/callback`. For Google choose a Web application.
3. Save the client ID and secret in Render’s environment settings and redeploy. Keep the secret out of the repository and your MCP client.
4. Add `https://your-service.onrender.com/mcp` to [ChatGPT](https://developers.openai.com/api/docs/guides/custom-mcp-server) or [Claude](https://support.claude.com/en/articles/11176164-use-connectors-to-extend-claude-s-capabilities) as a remote OAuth connector. Sign in as the owner and review the requesting app before allowing access.

[Laravel social login](https://laravel.com/rust/docs/social-login) checks the identity you use to approve a connection. Unless uses [oauth-provider](https://docs.rs/oauth-provider/) to register MCP clients and issue separate access tokens. The connected app can read and write the entire graph. Keep client confirmation enabled for `apply_edits`.

## Verify the connection

Replace the hostname in these checks. Health should return `ok`. The metadata should name your server as the issuer and its `/mcp` URL as the resource. The last request should return `401` with a `WWW-Authenticate` challenge.

```sh
base=https://your-service.onrender.com
curl -fsS "$base/healthz"
curl -fsS "$base/.well-known/oauth-protected-resource/mcp"
curl -i "$base/mcp"
```

Ask the connected client to run `list_claims`. An empty database starts at revision zero. The disk holds both `unless.sqlite3` for evidence and `unless.oauth.sqlite3` for grants. A restart clears pending sign-ins.

## Record the CERN observations

On an empty graph, pass this batch to `preview_edits`. To save it after review, add a unique `request_id` and send it to `apply_edits`. It follows the [same steps as the Rust program](/examples/cern/).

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

Both batch tools report `before`, `revision` and the revision after each edit in `revisions`. A preview’s new revision numbers are hypothetical. Use its `before` as the expected revision when saving.

- `changed` reports each claim’s previous and final standing. New claims have `from: null`.
- `grounds_only` lists claims whose standing held while their direct or upstream reasons changed.
- A batch can withdraw and restore the same source. Its net effect can be empty even though `changes_since` shows two events.

The first page covers up to 50 affected claims in key order. If `has_more` is true, call `impact` with the receipt’s `before`, `revision` and `next_after` as `after`. For previews, repeat the proposal with the same starting revision and `after`.

## Retry a write

Choose a fresh `request_id` for each intended write, such as a UUID. The graph keeps successful IDs and receipts for its lifetime. Retry a lost response with the identical edits, order, expected revision and ID. The server returns the saved receipt even if the graph has moved on. Reusing an ID for different input returns `request_id_conflict`.

Stable keys deduplicate definitions. A sequence of withdrawals and restorations can repeat, so use a request ID for those too. A `revision_conflict` calls for a fresh read and review. Batch validation errors identify the zero-based `edit_index` and `edit_key`. The whole batch rolls back.

## Choose a tool

| Tool | When to use it |
| --- | --- |
| `search` | Find up to 20 claims by words in the key, text or active sources. Use the result ID for fetch and metadata.claim for explain. |
| `fetch` | Retrieve the explanation for a search ID. The citation URL requires a bearer token too. |
| `list_claims` | Search keys, text, active and inactive sources or correction rationale. Inspect matches and created_revision. Page with `after`. |
| `explain` | Trace blockers and inactive reasons at any revision. Shared blockers appear once. After 50 paths, follow truncated branches by key. |
| `dependents` | Find downstream claims, including those with dormant reasons. |
| `critical_evidence` | Find essential observations at a revision. An empty result explains whether the claim has support. |
| `what_if_withdraw` | See lost and gained reasons, standing changes and already inactive reasons. |
| `changes_since` | Use `after` or `from_creation: true`. Read 20 events at a time and continue with `next_revision`. |
| `draft_conditions` | Turn proposed conditions into a reviewable rule or alternatives. |
| `preview_edits` | Test an ordered batch against a disposable copy of the graph. |
| `impact` | Compare two saved revisions or continue a receipt. |
| `apply_edits` | Submit an ordered batch. Supply `expected_revision` to reject a stale write. |

For full snapshots on replay and withdrawal previews, pass `audit: true`. On `explain`, this also includes active direct reasons alongside inactive ones. Each replay event includes one example path and the affected immediate branches.

Use `side` values `for` or `against`. Add a `premises` array of claim keys to a reason when every premise must hold. Use separate reasons for alternatives. A `withdraw` or `restore` edit takes a `reason` key. An `undercut` also takes a `source` and a `rationale`. Reusing a claim or reason key with a different definition rejects the batch.

## Run locally

Build with `docker build -t unless-mcp:local .`. For clients that launch stdio processes, use this configuration. The named volume preserves the graph across runs. Local clients with access to the container have full access to the graph. The two citation tools require a public hostname and are available only in HTTP mode.

```json
{
  "mcpServers": {
    "unless": {
      "command": "docker",
      "args": ["run", "--rm", "-i", "--network", "none", "-v", "unless-data:/data", "unless-mcp:local"]
    }
  }
}
```

For a native process, run `mise run mcp`. Set `UNLESS_DB` to choose a file. The default is `unless.sqlite3` in the working directory. For isolated tests, run `UNLESS_DB=:memory: mise run mcp`. Closing the process discards that graph.
