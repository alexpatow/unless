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
  for (const [line] of diff.matchAll(/[^\n]{1,1600}\n?|\n/gu)) {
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

type Finding = { path: string; line: number; body: string };
type Result = { complete: boolean; checks: string[]; findings: Finding[] };
type Message = {
  type: string;
  message?: { content?: readonly Block[] | string };
  structured_output?: Result;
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

const label = "<!-- unless-claude-review -->";

// Checks are plain text. Prevent Markdown directives and mentions in the summary.
function plain(text: string) {
  return text
    .replace(/[\r\n]/g, " ")
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll("@", "@\u200b");
}

export function verify(dir: string, count: number, messages: Message[], head: string) {
  if (!Number.isSafeInteger(count) || count < 1) throw Error("Review incomplete. Invalid part count.");
  const missing = missingParts(dir, count, messages);
  if (missing.length) throw Error(`Review incomplete. Missing full reads of ${missing.join(", ")}.`);
  const result = messages.findLast((event) => event.type === "result")?.structured_output;
  if (!result?.complete || !result.checks.some((check) => check.trim())) {
    throw Error("Review incomplete. No completed checks were returned.");
  }
  const comments = result.findings.map(({ path, line, body }) => {
    if (!path || !Number.isSafeInteger(line) || line < 1 || !body.trim())
      throw Error("Invalid review finding.");
    return { path, line, body: body.replaceAll("@", "@\u200b") };
  });
  const title = `Claude Code reviewed \`${head.slice(0, 12)}\``;
  const coverage = `Read ${count} of ${count} patch parts. Reported ${comments.length} new ${comments.length === 1 ? "finding" : "findings"}.`;
  const checks = result.checks.map((check) => `<pre>${plain(check)}</pre>`).join("\n");
  const body = `${label}\n**${title}**\n\n${coverage}\n\n<details><summary>Checks</summary>\n\n${checks}\n\n</details>`;
  return { body, comments };
}

export function previouslyReviewed(feedback: string) {
  return feedback
    .split("\n")
    .filter(Boolean)
    .some((line) => {
      const { author, body } = JSON.parse(line);
      return (
        (author === "claude[bot]" && body?.includes("## Code review")) ||
        (author === "github-actions[bot]" && body?.startsWith(label))
      );
    });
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
  const review = verify(dir, count, messages, required("HEAD_SHA"));
  console.log(
    `Read ${count}/${count} patch parts for ${required("HEAD_SHA").slice(0, 12)}. New findings: ${review.comments.length}.`,
  );
  appendFileSync(required("GITHUB_STEP_SUMMARY"), review.body + "\n");
  const feedback = readFileSync(join(dir, "feedback.jsonl"), "utf8");
  const quiet = !review.comments.length && previouslyReviewed(feedback);
  appendFileSync(required("GITHUB_OUTPUT"), `review=${quiet ? "quiet" : JSON.stringify(review)}\n`);
}
