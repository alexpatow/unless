# Host your own server

One Unless server can hold your personal research and the [workspaces](/docs/workspaces/) you share. The assistant runs in your MCP client. The server stores accepted edits in SQLite and evaluates the consequences. It needs no model API key.

For a private local setup, follow [Connect Unless](/docs/getting-started/). To try three local members without registering an OAuth app, run `mise run playground` from the repository.

## Choose a sign-in provider

Use one provider per server. For GitHub, each member can run `gh api user --jq .id` while signed in. For Google, use each account’s OpenID Connect subject. Verify the IDs before granting access.

| Setting | GitHub | Google |
| --- | --- | --- |
| Member ID | `github:<numeric-id>` | `google:<numeric-subject>` |
| Provider console | [New OAuth app](https://github.com/settings/applications/new) | [Google Cloud credentials](https://console.cloud.google.com/apis/credentials) |
| Callback path | `/auth/github/callback` | `/auth/google/callback` |
| Client ID variable | `GITHUB_CLIENT_ID` | `GOOGLE_CLIENT_ID` |
| Client secret variable | `GITHUB_CLIENT_SECRET` | `GOOGLE_CLIENT_SECRET` |

## Set membership

Create a file named `unless.access.json` outside the repository. Replace every placeholder with the member’s numeric ID. To run a server for yourself, keep one entry in `members` and omit `workspaces`.

```json
{
  "members": [
    {"id":"github:<ada>", "name":"Ada"},
    {"id":"github:<ravi>", "name":"Ravi"},
    {"id":"github:<lea>", "name":"Lea"}
  ],
  "workspaces": [
    {
      "id":"firm",
      "name":"Investment committee",
      "kind":"institution",
      "editors":["github:<ada>", "github:<ravi>"],
      "readers":["github:<lea>"]
    },
    {
      "id":"mobility",
      "name":"Mobility research",
      "kind":"team",
      "editors":["github:<ada>", "github:<ravi>"]
    }
  ]
}
```

Each shared workspace needs at least one editor. Use a unique ID of 1–64 lowercase letters, digits or hyphens. `personal` is reserved. The ID selects the stored graph, so keep it stable when renaming a workspace. Never reuse an ID for a different group.

Set `UNLESS_ACCESS` to the path of this file. Restart the server after changing membership. The server checks every request against the loaded directory, including requests using existing tokens. Removing someone from a workspace ends their access after the restart. Removing their member entry and all role assignments blocks their account. The edit history retains their contributions.

## Host it on Render

1. Connect [the repository](https://github.com/alexpatow/unless) as one [Docker web service](https://render.com/docs/docker). Use the root Dockerfile, command `/usr/local/bin/unless-mcp http` and health check `/healthz`. Mount a [persistent disk](https://render.com/docs/disks) at `/data`. The image defaults to `UNLESS_DB=/data/unless.sqlite3`. For an independent test, use a separate service, fresh disk and OAuth app.
2. Add `unless.access.json` as a [secret file](https://render.com/docs/configure-environment-variables) and set `UNLESS_ACCESS=/etc/secrets/unless.access.json`. Unless uses Render’s hostname. For a custom domain or another HTTPS host, set `UNLESS_HOST` to the hostname alone.
3. Register the application in your provider console. Use your HTTPS origin and callback path, such as `https://your-service.onrender.com/auth/github/callback`. For Google choose a Web application. Save the client ID and secret in the host’s environment settings and redeploy.
4. Add `https://your-service.onrender.com/mcp` to [ChatGPT](https://developers.openai.com/api/docs/guides/custom-mcp-server) or [Claude](https://support.claude.com/en/articles/11176164-use-connectors-to-extend-claude-s-capabilities) as a remote OAuth connector. Sign in with a listed account and check the requesting app and workspaces before approving.

[Laravel social login](https://laravel.com/rust/docs/social-login) checks the identity you use to approve a connection. Unless uses [oauth-provider](https://docs.rs/oauth-provider/) to register MCP clients and issue separate access tokens. The connected app acts with your current permissions, including access to workspaces added later. Keep client confirmation enabled for `apply_edits`.

## Verify the connection

Replace the hostname below. Health should return `ok`. The metadata should name your server as the issuer and its `/mcp` URL as the resource. The last request should return `401` with a `WWW-Authenticate` challenge.

```sh
base=https://your-service.onrender.com
curl -fsS "$base/healthz"
curl -fsS "$base/.well-known/oauth-protected-resource/mcp"
curl -i "$base/mcp"
```

Ask each client to run `list_workspaces`. Check its member ID, workspaces and roles. A fresh workspace starts at revision zero.

## Protect the record

The disk holds both `unless.sqlite3` for evidence and `unless.oauth.sqlite3` for grants. Anyone with direct access to the files can read private records. Restrict host access and back up the volume. A restart clears pending sign-ins.

The local `--member <provider:id>` option selects a test identity for trusted stdio processes that have direct access to the database and membership file. Keep that launcher local. Use the authenticated HTTP endpoint for other people.
