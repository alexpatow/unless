# Using the MCP server

Ask an agent which observations support a claim, check what would happen if you withdrew one, and save the revision for your next review. One server owns one SQLite graph.

## Host it on Render

Create a single [Docker web service](https://render.com/docs/docker) on a paid plan. Set the Docker command to `/usr/local/bin/unless-mcp http` and the health check path to `/healthz`. Mount a [persistent disk](https://render.com/docs/disks) at `/data` for the SQLite file. Redeploys briefly interrupt service. Keep backups of the database.

1. Choose an OAuth issuer that supports authorization code with PKCE, published signing keys and JWT access tokens for an API. Sign in there to find your account’s stable subject (`sub`).
2. Connect the repository to Render. Set `UNLESS_ISSUER` to the exact HTTPS issuer, including any trailing slash. Set `UNLESS_SUBJECT` to your subject. The service uses Render’s hostname unless you set `UNLESS_HOST` to a custom hostname.
3. Register the full URL `https://<hostname>/mcp` as the API audience with your issuer. Define the `unless` scope and grant it to the owner. The issuer must accept the client’s `resource` parameter for that audience. For Auth0, check [resource parameter compatibility](https://support.auth0.com/center/s/article/mcp-audience-error-with-auth0).
4. Register each client with the issuer using that client’s exact redirect URI, or use a mutually supported registration method. Add the HTTPS URL as a remote OAuth connector in [ChatGPT](https://developers.openai.com/api/docs/guides/custom-mcp-server) or [Claude](https://support.claude.com/en/articles/11176164-use-connectors-to-extend-claude-s-capabilities). Complete sign-in as the owner.

The issuer handles login, consent, client registration and refresh. Unless uses [OAuth resource server middleware](https://docs.rs/oauth-resource-server/) to discover signing keys and validate access tokens. The owner scope allows reads and writes across the entire graph. Keep client confirmation enabled for `apply_edits`.

## Verify the connection

Replace the hostname in these checks. Health should return `ok`. The metadata should name your issuer and resource. The last request should return `401` with a `WWW-Authenticate` challenge.

```sh
base=https://your-service.onrender.com
curl -fsS "$base/healthz"
curl -fsS "$base/.well-known/oauth-protected-resource/mcp"
curl -i "$base/mcp"
```

Ask the connected client to run `list_claims`. A fresh database has revision zero. The server refuses to start HTTP mode without the issuer, owner and a successful signing key lookup.

## Record the CERN observations

On an empty graph, pass this batch to `apply_edits`. It follows the [same steps as the Rust program](/examples/cern/).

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

## Choose a tool

| Tool | When to use it |
| --- | --- |
| `search` | Find up to 20 claims by words in the key, text or active sources. Returns revision-specific IDs and URLs over HTTP. |
| `fetch` | Retrieve the explanation for a search ID. The citation URL requires a bearer token too. |
| `list_claims` | Browse by key or wording. Pass `next_after` as `after` for another page. |
| `explain` | Read a claim at a revision. Omit the revision to include inactive reasons and missing premises. |
| `dependents` | Find downstream claims, including those with dormant reasons. |
| `critical_evidence` | Find individual observations whose removal eliminates all support. |
| `what_if_withdraw` | Preview a combination of withdrawals. |
| `changes_since` | Read up to 20 changes. Save `next_revision` and continue while `has_more` is true. |
| `apply_edits` | Submit an ordered batch. Supply `expected_revision` to reject a stale write. |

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

For a native process, run `mise run mcp`. Set `UNLESS_DB` to choose a file. The default is `unless.sqlite3` in the working directory.
