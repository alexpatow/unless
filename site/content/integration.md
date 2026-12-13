# Host your own server

One Unless server serves one owner and one graph. The assistant runs in your MCP client. The server stores accepted edits in SQLite and evaluates the consequences. It needs no model API key.

For a local setup, follow [Connect Unless](/docs/getting-started/). Use a hosted server when your client needs an HTTPS endpoint.

## Host it on Render

Use the Dockerfile at the repository root. Create a single [Docker web service](https://render.com/docs/docker) on a paid plan. Set the Docker command to `/usr/local/bin/unless-mcp http` and the health check path to `/healthz`. Mount a [persistent disk](https://render.com/docs/disks) at `/data` for the SQLite file. Redeploys briefly interrupt service. Keep backups of the database.

### Choose the owner

Set `UNLESS_OWNER` to the provider and your numeric account ID. For GitHub, run `gh api user --jq .id` while signed in. For Google, use your OpenID Connect subject. Choose one provider for this graph.

| Setting | GitHub | Google |
| --- | --- | --- |
| Owner format | `github:1234` | `google:1234` |
| Provider console | [New OAuth app](https://github.com/settings/applications/new) | [Google Cloud credentials](https://console.cloud.google.com/apis/credentials) |
| Callback path | `/auth/github/callback` | `/auth/google/callback` |
| Client ID variable | `GITHUB_CLIENT_ID` | `GOOGLE_CLIENT_ID` |
| Client secret variable | `GITHUB_CLIENT_SECRET` | `GOOGLE_CLIENT_SECRET` |

1. Connect [the repository](https://github.com/alexpatow/unless) to Render and set the owner. Unless uses Render’s hostname. For a custom domain, set `UNLESS_HOST` to the hostname alone.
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

## Keep the record private

Give access only to clients you trust with the entire graph. Store provider credentials in your host’s secret settings. Back up the volume before changing hosts. Test recovery on a separate service before relying on a backup. Local stdio clients have unrestricted access to their mounted graph.
