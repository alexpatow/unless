# Connect Unless

Unless gives your assistant a shared record of claims, sources and decisions. Connect to a server you control. The examples on this site are replays, so you can explore them without an account.

## Choose a connection

**ChatGPT or Claude** · Add the HTTPS address ending in `/mcp` as a remote OAuth connector in your client. Sign in with a member account and approve the connection. For a new instance, follow the [hosting guide](/docs/integration/).

**Desktop clients with local tools** · With Docker running, build the image from the [public repository](https://github.com/alexpatow/unless). A local connection needs no provider account or model key on the server.

```sh
git clone https://github.com/alexpatow/unless.git
cd unless
docker build -t unless-mcp:local .
```

Add the following entry to your client’s MCP configuration. Keep existing servers if you have them. The named volume preserves your graph when the client closes.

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

Reload the client. Ask it to run `list_workspaces` on Unless. Your personal workspace is the default. A fresh one starts at revision zero. If you’re [working with a team](/docs/workspaces/), name the workspace where you want the assistant to save your findings.

## Save a finding

Start with one paragraph from a paper, a memo or a meeting. You can try this with the [ATLAS paper](https://arxiv.org/abs/1207.7214).

> ATLAS reported a new particle near 126 GeV. Save that observation with arXiv:1207.7214 as the source. Show me the exact wording before you save it.

Read the proposed claim. The observation establishes a signal in a mass range. Leave the particle’s precise identity open. If the wording looks right, tell the assistant to save it.

## Start a fresh conversation

Use the same server. Give your assistant the [CMS result](https://arxiv.org/abs/1207.7235) and ask a question.

> Did we already have evidence for a new particle near 125–126 GeV? Preview counting CMS as a second independent reason. What would change if we set ATLAS aside?

Your agent can find the earlier claim, preview the new reason and test the combined edits. Either experiment alone supports this narrow finding in [our reconstruction](/examples/cern/). The answer stays the same while the dependency on ATLAS disappears. Nothing in a preview changes your saved record.

## Bring your own question

Try [finding connections](/docs/discovery/) across a few documents you know well. If the assistant cannot find your first observation, check that both conversations reached the same server and volume.
