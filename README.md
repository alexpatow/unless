# Unless

Unless is an MCP server that remembers the evidence behind your decisions. Share research with a team, keep your own judgments and see whose decisions a new report changes.

[Connect Unless](https://unless.alexpatow.com/docs/getting-started/) · [Finding connections](https://unless.alexpatow.com/docs/discovery/) · [Historical examples](https://unless.alexpatow.com/examples/) · [MCP tools](https://unless.alexpatow.com/docs/mcp/)

## Try it

Follow [an investor looking at Uber in 2010](https://unless.alexpatow.com/examples/uber/). Each entry includes the sources and the MCP calls behind the conversation.

Build the server from this checkout. Every member has a personal workspace and can join shared ones.

```sh
docker build -t unless-mcp:local .
```

Have your local MCP client launch this command over stdio. The named volume keeps your research between sessions.

```sh
docker run --rm -i --network none -v unless-data:/data unless-mcp:local
```

For remote clients, [host the same image](site/content/integration.md) with a membership file and connect over HTTPS with OAuth.

## Try it with a team

Two analysts read the same UberCab report in 2010. One sees demand. The other sees a shortage of cars. What happens to each decision if you set the report aside?

```sh
mise install
mise run playground
```

Open [the local playground](http://127.0.0.1:4747/). As Ada, preview and save the withdrawal of the October report. Switch to Ravi to see why his decision held. Try Lea to see the committee as a reader. Open **Try an MCP call** to run your own queries.

Three local MCP clients share a disposable SQLite database with fictional members. No provider credentials are needed. Restart for a fresh copy. See [Workspaces](site/content/workspaces.md) for the access rules.

## Bring a report

Give the report to your assistant and ask it to propose observations.

> Which figures matter to our decision? Keep the date, units and source for each. Check what we already have and show me the proposed changes before saving.

Your assistant interprets the material. Unless tracks the claims, their sources and the reasoning that connects them. After you save, another conversation can pick up the same evidence.

> Which decisions depend on that estimate? Would we reach the same conclusion without it?

## Development

Run `mise install` for the pinned tools. `mise run mcp` serves the graph locally.
`mise run site` builds and serves [the guide](site/README.md).
[Design](DESIGN.md) covers the reasoning engine.

Run `mise run ci` for the same checks GitHub runs on a pull request.
Use `mise run check`, `mise run test` or `mise run examples` to run a
subset. `mise run docker-test` checks recovery and membership across containers on a
temporary volume. `mise run playground-test` checks collaboration and isolation across three clients.
`mise tasks` lists the commands.

For automatic pull request reviews, install the Claude GitHub App on the
repository and set the Actions secret `CLAUDE_CODE_OAUTH_TOKEN`.
