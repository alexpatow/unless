import { cpSync, rmSync, mkdirSync } from "node:fs";
import { resolve } from "node:path";
import { stylesheet } from "./compile";

import { cases, readCase, type Case } from "./cases";
import type { Chapter } from "./templates";
const { readTrials } = await import("./field");
const { chapter, home, exampleIndex, examplePage } = await import("./templates");

process.chdir(resolve(import.meta.dir, ".."));
const out = "site/dist";
const target = resolve(process.env.CARGO_TARGET_DIR ?? "target");

function run(...cmd: string[]) {
  const result = Bun.spawnSync(cmd, { stderr: "inherit" });
  if (!result.success) throw new Error(`${cmd.join(" ")} failed\n${result.stdout.toString()}`);
  return result.stdout.toString();
}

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
run("cargo", "build", "--locked", "--quiet", "-p", "unless");
const examples: Case[] = [];
for (const item of cases) {
  const source = await Bun.file(`crates/unless/examples/${item.slug}.rs`).text();
  const output = run("cargo", "run", "--quiet", "--locked", "--example", item.slug);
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
const rustArgs = [
  "--edition=2024",
  "--extern",
  `unless=${target}/debug/libunless.rlib`,
  "-L",
  `dependency=${target}/debug/deps`,
];
const graphProgram = resolve(target, "debug", "unless-graph" + (process.platform === "win32" ? ".exe" : ""));
run("rustc", "site/graph.rs", ...rustArgs, "-o", graphProgram);
const graph = run(graphProgram)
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
    run("rustdoc", "--test", path, ...rustArgs);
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

run("cargo", "doc", "--locked", "--no-deps", "--quiet", "-p", "unless");
rmSync(out, { recursive: true, force: true });
mkdirSync(out, { recursive: true });
cpSync("site/public", out, { recursive: true });
cpSync(resolve(target, "doc"), out + "/api", {
  recursive: true,
  filter: (path) => !path.endsWith("/.lock"),
});
const fonts = [
  ["@fontsource-variable/geist", "geist-latin-wght-normal", "geist"],
  ["@fontsource/ibm-plex-mono", "ibm-plex-mono-latin-400-normal", "plex-mono"],
];
for (const [pkg, file, name] of fonts) {
  const dir = "site/node_modules/" + pkg;
  cpSync(dir + "/files/" + file + ".woff2", out + "/fonts/" + name + ".woff2");
  cpSync(dir + "/LICENSE", out + "/fonts/" + name + "-LICENSE.txt");
}
const reset = await Bun.file("site/public/style.css").text();
await Bun.write(out + "/style.css", reset + "\n" + stylesheet());
const trace = readTrials(run("cargo", "run", "--quiet", "--locked", "--example", "field_trials"));
await Bun.write(out + "/index.html", home(examples, graph));
await Bun.write(out + "/examples/index.html", exampleIndex(examples));
for (const [i, item] of examples.entries()) {
  await Bun.write(`${out}/examples/${item.slug}/index.html`, examplePage(item, examples[i + 1]));
}
await Bun.write(out + "/search.json", JSON.stringify(search));
for (const [index, page] of pages.entries()) {
  await Bun.write(
    `${out}/docs/${page.slug}/index.html`,
    chapter(pages, index, page.slug === "field-trials" ? trace : undefined),
  );
}
await Bun.write(out + "/docs/index.html", '<meta http-equiv="refresh" content="0;url=/docs/why-unless/">');
console.log(`Built ${examples.length} historical examples, ${pages.length} chapters and Rust API in ${out}`);
