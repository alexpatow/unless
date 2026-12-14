import { appendFileSync, readFileSync } from "node:fs";
import { basename, join } from "node:path";

function endMarker(dir: string, name: string) {
  return `End of review part ${basename(dir)}/${name}`;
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

type Result = { complete: boolean; checks: string[]; findings: string[]; blocker?: string };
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
  const list = (items: string[]) =>
    "<ul>\n" +
    items
      .filter((item) => item.trim())
      .map((item) => `<li>${plain(item)}</li>`)
      .join("\n") +
    "\n</ul>";
  const findings = result.findings.length ? list(result.findings) : "No new findings.";
  const coverage = `Read ${count}/${count} patch parts for \`${head.slice(0, 12)}\`.`;
  return `${coverage} ${toolStats(messages)}\n\n### Findings\n\n${findings}\n\n### Checks\n\n${list(result.checks)}\n`;
}

function required(key: string) {
  const value = process.env[key];
  if (!value) throw Error(`Review incomplete. Missing ${key}.`);
  return value;
}

if (import.meta.main) {
  const dir = required("PATCH_DIR");
  const count = Number(required("PART_COUNT"));
  const messages = JSON.parse(readFileSync(required("EXECUTION_FILE"), "utf8"));
  const summary = verify(dir, count, messages, required("HEAD_SHA"));
  console.log(summary.split("\n", 1)[0]);
  appendFileSync(required("GITHUB_STEP_SUMMARY"), summary);
}
