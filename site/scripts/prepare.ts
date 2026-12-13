import { cpSync, rmSync, mkdirSync } from "node:fs";
import { resolve } from "node:path";
import { stylesheet } from "./stylex";
import { buildLibrary } from "./rust";
import { renderCards } from "./social/cards";

import { cases } from "../src/data/cases";
import type { Chapter } from "./fragments";
import { icon } from "../src/icons";
const { readTrials, fieldStory } = await import("./field");
const { codeBlock, paragraph, prose, s, o } = await import("./fragments");

process.chdir(resolve(import.meta.dir, "../.."));
const out = "site/.generated/public";
rmSync(out, { recursive: true, force: true });
mkdirSync(out, { recursive: true });
cpSync("site/public", out, { recursive: true });
const { runExample } = await buildLibrary();

const chapters = [
  ["Start here", "why-unless"],
  ["Start here", "getting-started"],
  ["Start here", "integration"],
  ["Research", "discovery"],
  ["Research", "claims-and-reasons"],
  ["Research", "what-if"],
  ["Research", "field-trials"],
  ["Review", "monitoring"],
  ["Review", "history"],
  ["Review", "watches"],
  ["Review", "evaluation"],
  ["Reference", "mcp"],
  ["Reference", "technical-specs"],
  ["Reference", "errors"],
  ["Background", "origins"],
];
const pages: Chapter[] = [];
const search: { title: string; url: string; section: string; body: string }[] = [];
for (const item of cases) {
  search.push({
    title: item.title,
    url: `/examples/${item.slug}/`,
    section: "",
    body: [
      item.topic,
      item.year,
      item.summary,
      item.question,
      item.lesson,
      ...item.steps.map((step) =>
        [step.title, step.text, step.ask, step.answer, ...step.calls.map((c) => c.name)].join(" "),
      ),
    ].join(" "),
  });
}
// Render the homepage from the same engine as the runnable cases.
const graph = runExample("site/scripts/graph.rs")
  .trim()
  .split("\n")
  .map((row) => JSON.parse(row));
if (
  graph.length !== 8 ||
  graph.some((row) => row.length !== 3 || row.some((value: unknown) => typeof value !== "boolean"))
)
  throw Error("Incomplete graph states");
for (const [group, slug] of chapters) {
  const md = await Bun.file(`site/content/${slug}.md`).text();
  const title = md.split("\n")[0].slice(2);
  const html = Bun.markdown.html(md, { headings: { ids: true }, tables: true });
  pages.push({ group, slug, title, html });
  for (const block of html.split(/(?=<h2 )/)) {
    const section = block.match(/<h2 id="([^"]+)">(.+?)<\/h2>/);
    const url = `/docs/${slug}/` + (section ? "#" + section[1] : "");
    search.push({
      title,
      url,
      section: section?.[2] ?? "",
      body: block.replace(/<[^>]+>/g, " ").replace(/\s+/g, " "),
    });
  }
}

const fonts = [
  ["@fontsource-variable/geist", "geist-latin-wght-normal", "geist"],
  ["@fontsource/ibm-plex-mono", "ibm-plex-mono-latin-400-normal", "plex-mono"],
];
for (const [pkg, file, name] of fonts) {
  const dir = "site/node_modules/" + pkg;
  cpSync(dir + "/files/" + file + ".woff2", out + "/fonts/" + name + ".woff2");
  cpSync(dir + "/LICENSE", out + "/fonts/" + name + "-LICENSE.txt");
}
const base = await Promise.all(
  ["global", "field", "graph"].map((name) => Bun.file(`site/src/styles/${name}.css`).text()),
);
await Bun.write(out + "/style.css", [...base, stylesheet()].join("\n"));
const trace = readTrials(runExample("crates/unless/examples/field_trials.rs"));
const guide = {
  graph,
  story: fieldStory(trace, icon("arrow"), icon("left")),
  examples: cases.map(({ steps, ...item }) => ({
    ...item,
    steps: steps.map(({ text, calls, ...step }) => ({
      ...step,
      text: paragraph(text),
      calls: calls.map((c) => codeBlock(Bun.escapeHTML(JSON.stringify(c, null, 2)), true)),
    })),
  })),
  pages: pages.map(({ html, ...page }) => ({
    ...page,
    html: prose(html),
    sections: Array.from(html.matchAll(/<h2 id="([^"]+)">(.+?)<\/h2>/g), ([, id, text]) => ({ id, text })),
  })),
};
await renderCards(out, pages, cases);
await Bun.write(out + "/search.json", JSON.stringify(search));
await Bun.write("site/.generated/styles.json", JSON.stringify({ s, o }));
await Bun.write("site/.generated/guide.json", JSON.stringify(guide));

console.log(`Prepared ${cases.length} historical examples and ${pages.length} chapters`);
