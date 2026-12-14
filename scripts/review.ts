import { appendFileSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { basename, join } from "node:path";
import { execFileSync } from "node:child_process";

// A single large gh pr diff can be shortened before the model sees it.
// Keep sequential parts below Read's line and token limits.
export function splitPatch(diff: string) {
  const parts: string[] = [];
  let part = "";
  let lines = 0;
  let bytes = 0;
  // Read can also shorten individual long lines, even in a small file.
  for (const [line] of diff.matchAll(/[^\n]{1,950}\n?|\n/gu)) {
    const size = Buffer.byteLength(line);
    if (part && (lines >= 1000 || bytes + size > 16_000 || !part.endsWith("\n"))) {
      parts.push(part);
      part = "";
      lines = bytes = 0;
    }
    part += line;
    lines++;
    bytes += size;
  }
  if (part) parts.push(part);
  if (!parts.length) throw Error("Review incomplete. No diff was available.");
  return parts;
}

function endMarker(dir: string, name: string) {
  return `End of review part ${basename(dir)}/${name}`;
}

export function prepare(diff: string, temp: string) {
  const parts = splitPatch(diff);
  const dir = mkdtempSync(join(temp, "unless-review-"));
  for (const [index, part] of parts.entries()) {
    const name = `${index + 1}.patch`;
    writeFileSync(join(dir, name), part + "\n" + endMarker(dir, name) + "\n");
  }
  return { dir, count: parts.length };
}

type Block = {
  type: string;
  name?: string;
  id?: string;
  input?: { file_path?: string; offset?: number };
  tool_use_id?: string;
  is_error?: boolean;
  content?: unknown;
};

type Result = { complete: boolean; checks: string[]; blocker?: string };
type Message = {
  type: string;
  message?: { content?: readonly Block[] | string };
  structured_output?: Result;
  permission_denials?: { tool_name: string }[];
};

// The pinned action saves SDK messages locally even with public output disabled.
// Pair Read calls with their results. Never print a prompt, tool result or transcript.
export function missingParts(dir: string, count: number, messages: Message[]) {
  const missing = new Set(Array.from({ length: count }, (_, i) => `${i + 1}.patch`));
  const reads = new Map<string, string>();
  for (const event of messages) {
    const blocks = event.message?.content;
    if (!Array.isArray(blocks)) continue;
    for (const block of blocks) {
      if (event.type === "assistant" && block.type === "tool_use" && block.name === "Read" && block.id) {
        const path = block.input?.file_path;
        if (!path || (block.input?.offset ?? 1) > 1) continue;
        const name = path.slice(dir.length + 1);
        if (missing.has(name) && path === join(dir, name)) reads.set(block.id, name);
      }
      if (event.type === "user" && block.type === "tool_result" && !block.is_error) {
        const name = reads.get(block.tool_use_id ?? "");
        if (name && JSON.stringify(block.content ?? "").includes(endMarker(dir, name))) missing.delete(name);
      }
    }
  }
  return [...missing];
}

// Checks are plain text. Prevent Markdown directives and mentions in the summary.
function plain(text: string) {
  return text
    .replace(/[\r\n]/g, " ")
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll("@", "@\u200b");
}

// Report only known tool names and counts. Arguments, results and unknown names stay private.
export function toolStats(messages: Message[]) {
  const calls = messages.flatMap(({ type, message }) =>
    type === "assistant" && Array.isArray(message?.content) ? message.content : [],
  );
  const denied = messages.findLast(({ type }) => type === "result")?.permission_denials ?? [];
  const stats = [];
  for (const name of [
    "Read",
    "Grep",
    "Glob",
    "Agent",
    "Bash",
    "mcp__github_inline_comment__create_inline_comment",
  ]) {
    const n = calls.filter((b) => b.type === "tool_use" && b.name === name).length;
    const rejected = denied.filter((d) => d.tool_name === name).length;
    if (n || rejected) stats.push(`${name} × ${n}` + (rejected ? ` (${rejected} denied)` : ""));
  }
  return stats.join(", ");
}

export function verify(dir: string, count: number, messages: Message[], head: string) {
  if (!Number.isSafeInteger(count) || count < 1) throw Error("Review incomplete. Invalid part count.");
  const missing = missingParts(dir, count, messages);
  if (missing.length) throw Error(`Review incomplete. Missing full reads of ${missing.join(", ")}.`);
  const result = messages.findLast((event) => event.type === "result")?.structured_output;
  if (result?.complete !== true) {
    const blocker = result?.blocker?.trim() || "Claude did not confirm completion.";
    const reason = plain(blocker).replaceAll("::", ": :").replaceAll("##[", "## [").slice(0, 240);
    throw Error(`Review incomplete. ${reason} ${toolStats(messages)}`);
  }
  if (!result.checks.some((check) => check.trim())) {
    throw Error("Review incomplete. No completed checks were returned.");
  }
  const checks = result.checks.filter((check) => check.trim()).map((check) => `<li>${plain(check)}</li>`);
  const coverage = `Read ${count}/${count} patch parts for \`${head.slice(0, 12)}\`.`;
  return `${coverage} ${toolStats(messages)}\n\n<ul>\n${checks.join("\n")}\n</ul>\n`;
}

function required(key: string) {
  const value = process.env[key];
  if (!value) throw Error(`Review incomplete. Missing ${key}.`);
  return value;
}

if (import.meta.main && process.argv[2] === "prepare") {
  const range = `${required("BASE_SHA")}...${required("HEAD_SHA")}`;
  const diff = execFileSync("git", ["diff", "--no-color", "--no-ext-diff", "--no-textconv", range, "--"], {
    encoding: "utf8",
    maxBuffer: 32 * 1024 * 1024,
  });
  const { dir, count } = prepare(diff, required("RUNNER_TEMP"));
  appendFileSync(required("GITHUB_OUTPUT"), `dir=${dir}\ncount=${count}\n`);
}

if (import.meta.main && process.argv[2] === "verify") {
  const dir = required("PATCH_DIR");
  const count = Number(required("PART_COUNT"));
  const messages = JSON.parse(readFileSync(required("EXECUTION_FILE"), "utf8"));
  const summary = verify(dir, count, messages, required("HEAD_SHA"));
  console.log(summary.split("\n", 1)[0]);
  appendFileSync(required("GITHUB_STEP_SUMMARY"), summary);
}
