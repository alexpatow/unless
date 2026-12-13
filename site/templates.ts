import * as stylex from "@stylexjs/stylex";
import { s } from "./theme.stylex.js";
import { reasoningPlate } from "./graph";
import { fieldStory, type readTrials } from "./field";
import { o } from "./overview.stylex.js";
import type { Case } from "./cases";

const icons = {
  arrow: '<path d="M3 12h17m-7-7 7 7-7 7"/>',
  left: '<path d="M21 12H4m7-7-7 7 7 7"/>',
  external: '<path d="M5 19 19 5M5 5h14v14"/>',
  search: '<circle cx="10.5" cy="10.5" r="7"/><path d="m16 16 5 5"/>',
  close: '<path d="m5 5 14 14m0-14L5 19"/>',
  menu: '<path d="M3 7h18M3 17h18"/>',
  copy: '<rect x="8" y="8" width="12" height="13" rx="2"/><path d="M16 5V3H4v13h1"/>',
  down: '<path d="m6 9 6 6 6-6"/>',
};

function icon(name: keyof typeof icons, size = 17) {
  return `<svg width="${size}" height="${size}" viewBox="0 0 24 24" fill="none" stroke="currentColor"
    stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${icons[name]}</svg>`;
}

function cls(...styles: Parameters<typeof stylex.attrs>) {
  return stylex.attrs(...styles).class ?? "";
}

const description =
  "Unless is a Rust library that tracks what needs to be true for an idea to work. When evidence changes, see what becomes possible and what no longer holds.";
const version = (await Bun.file(new URL("../Cargo.toml", import.meta.url)).text()).match(
  /^version = "([^"]+)"/m,
)?.[1];
const brand = `<a class="${cls(s.logo)}" href="/"><img src="/mark.svg" width="28" height="25" alt="">Unless<span class="${cls(s.version)}">v${version}</span></a>`;
const tabs = [
  ["Overview", "/"],
  ["Guide", "/docs/why-unless/"],
  ["Examples", "/examples/"],
  ["Rust API" + icon("external", 14), "/api/unless/"],
];
const search = `<dialog id="search" class="${cls(s.modal)}" aria-label="Search documentation">
  <div class="${cls(s.searchBox)}">${icon("search")}<input class="${cls(s.input)}" type="search" placeholder="Search the guide…" aria-label="Search the guide">
    <button aria-label="Close search">${icon("close")}</button>
  </div>
  <div class="results ${cls(s.results)}"></div>
  <template id="result"><a class="${cls(s.result)}"><span></span><small class="${cls(s.resultHint)}"></small></a></template>
</dialog>`;

function layout(title: string, content: string, section = "Overview", summary = description) {
  const links = (kind: "desktop" | "mobile" | "footer") =>
    tabs
      .map(([text, href]) => {
        const current = text === section;
        const style =
          kind === "desktop"
            ? cls(s.navLink, current && s.selected)
            : kind === "mobile"
              ? cls(s.smallLink)
              : cls(s.footerLink);
        return `<a href="${href}" ${current ? 'aria-current="page"' : ""} class="${style}">${text}</a>`;
      })
      .join("");
  return `<!doctype html>
<html lang="en"><head>
<meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>${title}</title>
<meta name="description" content="${Bun.escapeHTML(summary)}">
<meta property="og:title" content="${title}">
<meta property="og:description" content="${Bun.escapeHTML(summary)}">
<meta name="twitter:card" content="summary">
<link rel="icon" href="/mark.svg" type="image/svg+xml">
<link rel="preload" href="/fonts/geist.woff2" as="font" type="font/woff2" crossorigin>
<link rel="preload" href="/fonts/plex-mono.woff2" as="font" type="font/woff2" crossorigin>
<link rel="stylesheet" href="/style.css">
<script src="/app.js" defer></script>
</head>
<body class="${cls(s.page)}">
<a class="skip" href="#main">Skip to content</a>
<header class="${cls(s.header)}"><div class="${cls(s.frame, s.bar)}">
  ${brand}
  <nav class="${cls(s.nav)}" aria-label="Main">${links("desktop")}</nav>
  <button class="search-trigger ${cls(s.searchButton)}" aria-label="Search documentation">${icon("search", 19)}<span class="${cls(s.desktop)}">Search</span><kbd class="${cls(s.desktop, s.shortcut)}">⌘ K</kbd></button>
  <button class="menu-trigger ${cls(s.mobile)}" aria-controls="mobile-menu" aria-label="Menu" aria-expanded="false">${icon("menu", 21)}</button>
</div>
<nav id="mobile-menu" class="${cls(s.frame, s.smallNav, s.mobile)}" aria-label="Mobile" hidden>${links("mobile")}</nav></header>
${content}
<footer class="${cls(s.frame, s.footer)}">${brand}<nav class="${cls(s.footerNav)}" aria-label="Footer">${links("footer")}</nav></footer>
${search}
</body></html>`;
}

function codeBlock(code: string, wrap = false, step = false) {
  return `<pre class="${cls(s.pre, step && o.step)}"><button class="${cls(s.copy)}" aria-label="Copy code">${icon("copy")}</button><code class="${cls(s.sample, wrap && s.wrap)}">${code}</code></pre>`;
}

// Highlight only the Rust source we render directly from the crate.
function rust(source: string) {
  const tokens =
    /(\/\/[^\n]*|"(?:\\.|[^"\\])*"|\b(?:use|pub|fn|let|mut|if|else|while|return|assert_eq|assert|println|Some|Ok)\b)/g;
  return source
    .split(tokens)
    .map((token, i) => {
      const text = Bun.escapeHTML(token);
      if (i % 2 === 0) return text;
      const style = token.startsWith("//") ? o.note : token.startsWith('"') ? o.string : o.token;
      return `<span class="${cls(style)}">${text}</span>`;
    })
    .join("");
}

function caseRows(items: Case[]) {
  return items
    .map(
      ({ slug, title, summary, year, topic, method }) => `
    <a class="${cls(o.row)}" href="/examples/${slug}/">
      <span class="${cls(o.eyebrow)}">${year} · ${topic}</span>
      <div class="${cls(o.item)}"><div class="${cls(o.caseName)}">${title}</div>
        <p class="${cls(o.summary)}">${summary}</p>
      </div>
      <span class="${cls(o.method)}">${method}()</span>${icon("arrow", 22)}
    </a>`,
    )
    .join("");
}

export function home(items: Case[], graph: boolean[][]) {
  const cern = items.find((item) => item.slug === "cern");
  if (!cern) throw Error("Missing CERN case");
  const snippet = cern.blocks[2].split("\nfor event")[0];
  return layout(
    "Unless — The future has dependencies",
    `
    <main id="main" class="${cls(s.frame)}">
      <section class="${cls(o.hero)}">
        <h1 class="${cls(o.title)}">The future has<br>dependencies.</h1>
        <div>
          <p class="${cls(o.intro)}">${description}</p>
          <div class="${cls(o.calls)}">
            <a class="${cls(o.call)}" href="/docs/getting-started/">Get started ${icon("arrow", 16)}</a>
            <a class="${cls(o.call, o.secondary)}" href="/examples/">Explore examples ${icon("arrow", 16)}</a>
          </div>
        </div>
      </section>
      <figure class="${cls(o.figure)}">
        <div class="${cls(o.plot)}" data-graph data-states='${JSON.stringify(graph)}'>
          ${reasoningPlate(cls(o.layer))}
        </div>
        <figcaption>
          <div class="${cls(o.legend)}"><span>Evidence</span><span>Claims</span><span>Decision</span></div>
          <div class="${cls(o.transport)}" data-transport hidden>
            <div class="${cls(o.controls)}">
              <button type="button" data-play aria-label="Play sequence">
                <svg width="16" height="16" viewBox="0 0 16 16" fill="currentColor" aria-hidden="true">
                  <path d="M4 2L14 8 4 14Z"/><path d="M3 2h3v12H3zM10 2h3v12h-3z"/>
                </svg>
              </button>
              <button type="button" data-prev-step aria-label="Previous step">${icon("left")}</button>
              <span class="${cls(o.counter)}" data-step></span>
              <button type="button" data-next-step aria-label="Next step">${icon("arrow")}</button>
            </div>
            <p class="${cls(o.status)}" role="status" aria-atomic="true"></p>
            <button type="button" data-reset>Reset</button>
          </div>
        </figcaption>
      </figure>
      <script type="module" src="/streams.js"></script>
      <section class="${cls(o.rule, o.columns)}">
        <div><h2 class="${cls(o.heading)}">What needs to be true?</h2>
          <p class="${cls(o.text)}">A decision can outlive the conversation where you made it. Write down what you’d have to believe to say yes, then connect each belief to the evidence behind it.</p>
          <p class="${cls(o.text)}">At CERN, two experiments reported a new particle on the same day. Suppose you’ve already recorded the ATLAS result. When CMS reports the same finding, do you send another alert?</p>
          <div class="${cls(s.links)}"><a class="${cls(s.link)}" href="/docs/why-unless/">Why Unless? ${icon("arrow")}</a></div>
        </div>
        <div class="${cls(o.program)}">
          <div class="${cls(o.eyebrow)}">CERN · Two experiments, one finding</div>
          ${codeBlock(rust(snippet), true)}
          <p class="${cls(o.text, o.small)}">In this model, either observation is enough. CMS changes the evidence behind the finding. The finding still holds, even if you set ATLAS aside. <a class="${cls(s.docLink)}" href="/examples/cern/">See the full reconstruction</a>.</p>
        </div>
      </section>
      <section class="${cls(o.rule, o.columns)}">
        <div><h2 class="${cls(o.heading)}">Inside your application</h2>
        <div class="${cls(s.links)}"><a class="${cls(s.link)}" href="/docs/integration/">Integration guide ${icon("arrow")}</a>
        <a class="${cls(s.link)}" href="/docs/technical-specs/">Technical specs ${icon("arrow")}</a></div></div>
        <div>
          <p class="${cls(o.text, o.first)}">Unless runs in your Rust process using the standard library. Your application reads reports, checks measurements and decides which evidence to accept. Pass the engine a source ID and the claim it supports or challenges.</p>
          <p class="${cls(o.text)}">A watch gives you the old explanation, the new one and the path between the edit and the decision. Update a memo when a reason changes. Bring the decision back for review when its last justification falls away.</p>
          <p class="${cls(o.text)}">Keep the graph in memory, save it in SQLite, or let an agent query it through the <a class="${cls(s.docLink)}" href="/docs/mcp/">MCP server</a>.</p>
        </div>
      </section>
      <section class="${cls(o.cases)}">
        <div class="${cls(o.line, o.indexTitle)}"><h2 class="${cls(o.heading)}">Examples from history</h2>
        <a class="${cls(s.link)}" href="/examples/">All examples ${icon("arrow")}</a></div>
        ${caseRows(items)}
      </section>
    </main>`,
  );
}

export function exampleIndex(items: Case[]) {
  return layout(
    "Examples · Unless",
    `
    <main class="${cls(s.frame, o.cases)}" id="main">
      <header class="${cls(o.lead)}">
        <h1 class="${cls(o.title)}">Choose a question</h1>
        <p class="${cls(o.deck)}">Run any case from the repository root. Compare your output with the results below, then follow each call back to the historical record. The rules are our reconstruction.</p>
      </header>
      ${items
        .map(
          ({ slug, title, question, lesson, output }) => `
        <section class="${cls(o.rule, o.columns)}">
          <div>
            <h2 class="${cls(o.subheading)}">${question}</h2>
            <p class="${cls(o.text)}">${lesson}</p>
            <div class="${cls(s.links)}"><a class="${cls(s.link)}" href="/examples/${slug}/">${title} ${icon("arrow")}</a></div>
          </div>
          <div class="${cls(o.program)}">
            ${codeBlock("cargo run --quiet --example " + slug, true)}
            <pre class="${cls(o.output)}">${Bun.escapeHTML(output)}</pre>
          </div>
        </section>`,
        )
        .join("")}
    </main>`,
    "Examples",
  );
}

function paragraph(text: string) {
  const html = Bun.markdown
    .html(text)
    .trim()
    .replace(/^<p>|<\/p>$/g, "");
  return `<p class="${cls(o.text)}">${html.replaceAll("<a ", `<a class="${cls(s.docLink)}" `).replaceAll("<code>", `<code class="${cls(s.inlineCode)}">`)}</p>`;
}

export function examplePage(item: Case, next?: Case) {
  const { slug, title, year, topic, summary, blocks, steps, source, output } = item;
  return layout(
    `${title} · Unless`,
    `
    <main class="${cls(s.frame, o.cases)}" id="main">
      <header class="${cls(o.lead)}">
        <div class="${cls(o.line)}"><a class="${cls(o.back)}" href="/examples/">${icon("left")} Examples</a><span class="${cls(o.eyebrow)}">${year} · ${topic}</span></div>
        <h1 class="${cls(o.title, o.caseTitle)}">${title}</h1>
        <p class="${cls(o.deck)}">${summary}</p>
        <div class="${cls(s.links)}"><a class="${cls(s.link)}" href="#run">Run the full program ${icon("down")}</a><span class="${cls(o.small)}">A historical reconstruction using Unless</span></div>
      </header>
      ${steps
        .map(
          (step, i) => `<section class="${cls(o.rule, o.columns)}">
        <div><h2 class="${cls(o.subheading)}">${step.title}</h2>${paragraph(step.text)}${paragraph(step.model)}</div>
        ${codeBlock(rust(blocks[i]), true, true)}
      </section>`,
        )
        .join("")}
      <section id="run" class="${cls(o.rule, o.columns)}">
        <div><h2 class="${cls(o.subheading)}">Run the full program</h2><p class="${cls(o.text)}">From the repository root, run the example with Cargo. The output here comes from the same program, executed when the site builds.</p>
        <div class="${cls(s.links)}"><a class="${cls(s.link)}" href="/docs/getting-started/">Set up Rust ${icon("arrow")}</a><a class="${cls(s.link)}" href="/api/unless/struct.Engine.html">Engine API ${icon("external")}</a></div></div>
        <div><div class="${cls(o.eyebrow)}">Command</div>${codeBlock("cargo run --quiet --example " + slug, true)}
        <div class="${cls(o.eyebrow)}">Output</div><pre class="${cls(o.output)}">${Bun.escapeHTML(output)}</pre></div>
      </section>
      <details class="${cls(o.disclosure)}" open><summary class="${cls(o.source)}">crates/unless/examples/${slug}.rs</summary>${codeBlock(rust(source.trimEnd()), true)}</details>
      <a class="${cls(s.next)}" href="${next ? "/examples/" + next.slug + "/" : "/examples/"}"><span class="${cls(s.push)}">${next ? "Next" : "Back to"}</span>${next?.title ?? "All examples"} ${icon("arrow")}</a>
    </main>`,
    "Examples",
    summary,
  );
}

export type Chapter = { slug: string; title: string; group: string; html: string };
function prose(html: string) {
  const rewriter = new HTMLRewriter();
  for (const [selector, style] of [
    ["h1", s.docTitle],
    ["h2", s.docHeading],
    ["h3", s.docSubheading],
    ["p", s.docText],
    ["a", s.docLink],
    ["th,td", s.cell],
    ["table", s.table],
    ["blockquote", s.quote],
    ["code", s.inlineCode],
  ] as const) {
    rewriter.on(selector, {
      element(el) {
        el.setAttribute("class", cls(style));
      },
    });
  }
  rewriter.on("table", {
    element(el) {
      el.before(`<div class="${cls(s.tableWrap)}">`, { html: true });
      el.after("</div>", { html: true });
    },
  });
  let first = true;
  rewriter.on("p", {
    element(el) {
      if (first) el.setAttribute("class", cls(s.docText, s.docLead));
      first = false;
    },
  });
  return rewriter
    .transform(html)
    .replace(/<pre><code[^>]*>([\s\S]*?)<\/code><\/pre>/g, (_, code) => codeBlock(code));
}

export function chapter(pages: Chapter[], index: number, trace?: ReturnType<typeof readTrials>) {
  const page = pages[index],
    next = pages[index + 1];
  const contents = pages
    .map(
      (
        p,
        i,
      ) => `${pages[i - 1]?.group !== p.group ? `<div class="${cls(s.group, i > 0 && s.groupGap)}">${p.group}</div>` : ""}
    <a class="${cls(s.chapterLink, p === page && s.here)}" href="/docs/${p.slug}/" ${p === page ? 'aria-current="page"' : ""}>${p.title}</a>`,
    )
    .join("");
  const sections = Array.from(
    page.html.matchAll(/<h2 id="([^"]+)">(.+?)<\/h2>/g),
    (m) => `<a class="${cls(s.chapterLink, s.tocLink)}" href="#${m[1]}">${m[2]}</a>`,
  ).join("");
  return layout(
    page.title + " · Unless",
    `
    <main id="main" class="${cls(s.frame, s.book)}">
      <aside class="${cls(s.sidebar)}"><nav aria-label="Documentation">${contents}</nav></aside>
      <details class="${cls(s.chapters, s.mobile)}"><summary class="${cls(s.summary)}">All chapters ${icon("down")}</summary>${contents}</details>
      <article class="${cls(s.article)}"><div class="${cls(s.group)}">${page.group}</div>
        ${prose(page.html)}
        <a class="${cls(s.next)}" href="${next ? "/docs/" + next.slug + "/" : "/"}">
          <span class="${cls(s.push)}">Next</span> ${next?.title ?? "Overview"} ${icon("arrow")}</a>
      </article>
      <nav class="${cls(s.sidebar, s.sections)}" aria-label="On this page"><div class="${cls(s.group)}">On this page</div>${sections}</nav>
    </main>
    ${trace ? `<div class="${cls(s.frame)}">${fieldStory(trace, icon("arrow"), icon("left"))}</div><script src="/field.js" defer></script>` : ""}`,
    "Guide",
  );
}
