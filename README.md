# Unless

Unless is an MCP server that remembers the evidence behind your decisions. Ask your assistant to find connections across past research, test an assumption or explain why you made a call.

[Connect Unless](https://unless.alexpatow.com/docs/getting-started/) · [Finding connections](https://unless.alexpatow.com/docs/discovery/) · [Historical examples](https://unless.alexpatow.com/examples/) · [MCP tools](https://unless.alexpatow.com/docs/mcp/)

## Try it

Follow [an investor looking at Uber in 2010](https://unless.alexpatow.com/examples/uber/). Each entry includes the sources and the MCP calls behind the conversation.

To run your own graph, build the image from this checkout.

```sh
docker build -t unless-mcp:local .
```

Have your local MCP client launch this command over stdio. The named volume keeps your research between sessions.

```sh
docker run --rm -i --network none -v unless-data:/data unless-mcp:local
```

For remote clients, [host a server](https://unless.alexpatow.com/docs/integration/) and connect over HTTPS with OAuth. Each server stores one owner’s graph in SQLite.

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
subset. `mise run docker-test` tests recovery across two containers using a
temporary volume. `mise tasks` lists the commands.

Set the repository Actions secret `CLAUDE_CODE_OAUTH_TOKEN` for automatic
reviews of non-draft pull requests from this repository. The Claude Code
Review run summary shows patch coverage and the scenarios checked. GitHub
Actions posts the first review and any new findings. Install the Claude
GitHub App for separate `@claude` requests.
