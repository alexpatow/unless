# Using the MCP server

Ask an agent which observations support a claim, check what would happen if you withdrew one, and save the revision for your next review. One server owns one SQLite graph.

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
