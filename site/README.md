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

## Link previews

The build renders one 1200 × 630 PNG for each page using the fonts and flag
from the site. The canonical origin lives in `astro.config.mjs`. Set chapter
descriptions and select pages with a video in `src/data/sharing.ts`.

The homepage animation and video share the source changes in
[`public/story.js`](public/story.js). Rust evaluates the graph for both.
The video’s timing and captions live in [`overview.ts`](scripts/social/overview.ts).

The MP4 files ship with the site. To regenerate them, run `bun run render:video`
from `site/` with FFmpeg on your path. Pass `unless`, `uber` or `orbit` to render a single film.
