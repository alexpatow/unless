# Unless

Unless is a Rust library that tracks why you made a decision. Change one piece of evidence and it shows you which conclusions still hold.

[Getting started](https://unless.alexpatow.com/docs/getting-started/) · [Examples](https://unless.alexpatow.com/examples/) · [Rust API](https://unless.alexpatow.com/api/unless/) · [MCP guide](https://unless.alexpatow.com/docs/mcp/)

## Try it

```sh
mise install
mise run site
```

Start with [the guide](http://127.0.0.1:4321/docs/why-unless/), then read
[how to integrate Unless](http://127.0.0.1:4321/docs/integration/) or the
[technical specifications](http://127.0.0.1:4321/docs/technical-specs/).
The [historical examples](http://127.0.0.1:4321/examples/) pair primary
sources with runnable Rust reconstructions. Run them from the checkout.

```sh
cargo run --example ingenuity
cargo run --example uber
cargo run --example orbit
cargo run --example cern
cargo run --example netflix
cargo run --example bicep2
```

Run `mise run demo` to see how one price change affects three archived
investment decisions. Try `mise run demo trial` to change the trial terms instead.

## Use it in Rust

Add the library to a project beside this checkout with
`cargo add --path ../unless/crates/unless`. Keep the engine alive for as
long as you need its history.

- Use `support` and `oppose` for direct observations. Use `support_if` and
  `oppose_if` for arguments that require other claims.
- Ask `critical_evidence` which observations could individually remove
  all support. Use `what_if_withdraw` to try a combination.
- Use `dependents` to find claims downstream of a premise. To see the
  changes themselves, pass a snapshot revision to `watch` and call `poll`.
  An alert includes the original cause and a path to the watched claim.

Two smaller examples cover [watching one reason change](crates/unless/examples/first_change.rs)
and [previewing a withdrawal](crates/unless/examples/preview.rs).

[Design](DESIGN.md) covers the reasoning model. Run `cargo doc --open`
for the Rust API.

## Connect an agent

[Host the MCP server on Render](site/content/mcp.md) as a Docker web
service. Laravel handles Google or GitHub sign-in for one owner. The
server issues its own MCP tokens and stores grants and evidence on a
persistent disk. Connect a client to `https://<hostname>/mcp` after
registering the provider callback.

To run the same graph over local stdio, build the image and let your MCP
client launch the second command. Keep stdin open and omit the TTY.

```sh
mise run docker-build
docker run --rm -i --network none -v unless-data:/data unless-mcp:local
```

The [SQLite crate](crates/unless-sqlite/src/lib.rs) can also be embedded on
its own. It records stable keys and ordered edits, replays history when
the process starts and checks an optional revision before each batch.
The core Rust library has no external dependencies.

## Development

Run `mise run ci` for the same checks GitHub runs on a pull request.
Use `mise run check`, `mise run test` or `mise run examples` to run a
subset. `mise run docker-test` tests recovery across two containers using a
temporary volume. `mise tasks` lists the commands.

For automatic pull request reviews, install the Claude GitHub App on the
repository and set the Actions secret `CLAUDE_CODE_OAUTH_TOKEN`.

## Writing the guide

The [site guide](site/README.md) covers Astro pages, StyleX and the Vercel build.
The reasoning model comes from [DESIGN.md](DESIGN.md). Write the rest
of the guide in [site/content](site/content). Register new chapters
in [site/scripts/prepare.ts](site/scripts/prepare.ts). Use fenced Rust blocks for runnable
examples or `{{example:preview}}` to include a program from the crate.

For the Examples section, pair a source-linked reconstruction in
[site/src/data/cases.ts](site/src/data/cases.ts) with a program in [crates/unless/examples](crates/unless/examples).
Separate steps in `main` with a blank line and a standalone comment. The
site runs the program and displays its source and output.

`mise run site-build` runs the historical examples, tests the snippets, compiles StyleX
and builds the static site in `site/dist`. Run it again after editing and
reload the page. Set `PORT` to change the local server port.
