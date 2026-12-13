import { cpSync, rmSync, mkdirSync } from "node:fs";
import { resolve } from "node:path";
import { stylesheet } from "./stylex";
import { buildLibrary } from "./rust";
import { renderCards } from "./social/cards";

import { cases, readCase, type Case } from "../src/data/cases";
import type { Chapter } from "./fragments";
import { icon } from "../src/icons";
const { readTrials, fieldStory } = await import("./field");
const { codeBlock, paragraph, prose, rust, s, o } = await import("./fragments");

process.chdir(resolve(import.meta.dir, "../.."));
const out = "site/.generated/public";
rmSync(out, { recursive: true, force: true });
mkdirSync(out, { recursive: true });
cpSync("site/public", out, { recursive: true });
const { version, runExample, testMarkdown } = await buildLibrary(out + "/api");

const chapters = [
  ["Introduction", "why-unless"],
  ["Introduction", "getting-started"],
  ["Introduction", "monitoring"],
  ["Introduction", "evaluation"],
  ["Introduction", "designing-a-watch"],
  ["Integration", "integration"],
  ["Integration", "mcp"],
  ["Integration", "field-trials"],
  ["Integration", "discovery"],
  ["Integration", "history"],
  ["Integration", "release"],
  ["Reference", "technical-specs"],
  ["Reference", "claims-and-reasons"],
  ["Reference", "what-if"],
  ["Reference", "watches"],
  ["Reference", "errors"],
  ["Reference", "model"],
  ["Background", "origins"],
];
const pages: Chapter[] = [];
const search: { title: string; url: string; section: string; body: string }[] = [];
const examples: Case[] = [];
for (const item of cases) {
  const path = `crates/unless/examples/${item.slug}.rs`;
  const source = await Bun.file(path).text();
  const output = runExample(path);
  examples.push(readCase(item, source, output));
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
      ...item.steps.map((step) => step.text + " " + step.model),
      source,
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
  const path = slug === "model" ? "DESIGN.md" : `site/content/${slug}.md`;
  let md = await Bun.file(path).text();
  const title = md.split("\n")[0].slice(2);
  if (md.includes("```rust")) {
    testMarkdown(path);
  }
  for (const [tag, name] of md.matchAll(/\{\{example:(\w+)\}\}/g)) {
    const file = Bun.file(`crates/unless/examples/${name}.rs`);
    md = md.replace(tag, "```rust\n" + (await file.text()) + "```");
  }
  for (const [tag, name, index] of md.matchAll(/\{\{excerpt:(\w+):(\d+)\}\}/g)) {
    const block = examples.find((item) => item.slug === name)?.blocks[Number(index)];
    if (!block) throw Error("Missing historical excerpt " + tag);
    md = md.replace(tag, "```rust\n" + block + "\n```");
  }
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
const cern = examples.find((item) => item.slug === "cern");
if (!cern) throw Error("Missing CERN case");
const snippet = codeBlock(rust(cern.blocks[2].split("\nfor event")[0]), true);

const guide = {
  version,
  snippet,
  graph,
  story: fieldStory(trace, icon("arrow"), icon("left")),
  examples: examples.map(({ source, blocks, steps, ...item }) => ({
    ...item,
    command: codeBlock(`cargo run --quiet --example ${item.slug}`, true),
    source: codeBlock(rust(source.trimEnd()), true),
    steps: steps.map((step, i) => ({
      title: step.title,
      text: paragraph(step.text) + paragraph(step.model),
      code: codeBlock(rust(blocks[i]), true, true),
    })),
  })),
  pages: pages.map(({ html, ...page }) => ({
    ...page,
    html: prose(html),
    sections: Array.from(html.matchAll(/<h2 id="([^"]+)">(.+?)<\/h2>/g), ([, id, text]) => ({ id, text })),
  })),
};
await renderCards(out, pages, examples);
await Bun.write(out + "/search.json", JSON.stringify(search));
await Bun.write("site/.generated/styles.json", JSON.stringify({ s, o }));
await Bun.write("site/.generated/guide.json", JSON.stringify(guide));

console.log(`Verified ${examples.length} historical examples and ${pages.length} chapters`);
