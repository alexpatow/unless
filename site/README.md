# Unless documentation

Run `mise install` and `mise run site` from the repository root. Open
[localhost:4321](http://127.0.0.1:4321/). Set `PORT` to change the preview port.
Use `mise run site-build` after edits, then reload the preview.

Bun installs dependencies and runs Astro. The build compiles the core library
with `rustc`, executes the examples, checks the Rust snippets with `rustdoc`
and generates the API reference. Astro renders the resulting data to static
pages. Only files under `dist/` ship to the browser.

## Where to edit

| Change | Source |
| --- | --- |
| Routes and page layouts | [src/pages](src/pages) and [src/components](src/components) |
| Guide chapters | [content](content) and the chapter list in [scripts/prepare.ts](scripts/prepare.ts) |
| Historical cases | [src/data/cases.ts](src/data/cases.ts) and [Rust examples](../crates/unless/examples) |
| Typography, layout and interaction states | [src/styles](src/styles) |
| Search, graph and field trial controls | [public](public) |

StyleX handles components. The CSS files cover global rules, animated graph
states and field trial transitions. The build writes compiled styles, verified
example output and page data to `.generated/`. Edit the sources above.

## Vercel

Import the repository with its root directory set to the repository root.
[vercel.json](../vercel.json) selects the static output in `site/dist`.
The [build script](scripts/vercel.sh) installs the versions of Rust and Bun
from [mise.toml](../mise.toml) when missing, then runs the same frozen install
and build as the local task. Run `bash site/scripts/vercel.sh` from the root
to check the deployment build. The documentation needs no environment
variables, database or server credentials.
