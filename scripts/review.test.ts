import { afterAll, describe, expect, test } from "bun:test";
import { readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { missingParts, prepare, splitPatch, toolStats, verify } from "./review";

const head = "1234567890abcdef";
const changes = "++ Évidence\n".repeat(2200);

function read(dir: string, number: number, offset = 1) {
  const file_path = join(dir, number + ".patch");
  const id = "tool-" + number;
  const call = { type: "tool_use", id, name: "Read", input: { file_path, offset } };
  const result = {
    type: "tool_result",
    tool_use_id: id,
    content: readFileSync(file_path, "utf8"),
  };
  return [
    { type: "assistant", message: { content: [call] } },
    { type: "user", message: { content: [result] } },
  ] as const;
}

const clean = {
  type: "result",
  structured_output: { complete: true, checks: ["A stale write returns a conflict."] },
};

test("patch splitting is lossless, bounded by bytes and lines and rejects an empty diff", () => {
  for (const diff of [
    changes,
    "🍊".repeat(1000).concat("\n").repeat(11),
    "-before\n+after",
    "+" + "X".repeat(40000) + "\n",
  ]) {
    const parts = splitPatch(diff);
    expect(parts.join("")).toBe(diff);
    for (const part of parts) {
      expect(part.split("\n").every((line) => line.length <= 1900)).toBe(true);
      expect(Buffer.byteLength(part)).toBeLessThanOrEqual(16000);
      expect(part.trimEnd().split("\n").length).toBeLessThanOrEqual(1000);
    }
  }
  expect(() => splitPatch("")).toThrow("No diff");
});

describe("review coverage", () => {
  const { dir, count } = prepare(changes, tmpdir());
  const reads = Array.from({ length: count }, (_, i) => read(dir, i + 1)).flat();
  afterAll(() => rmSync(dir, { recursive: true, force: true }));

  test("a complete review may legitimately have no findings", () => {
    const summary = verify(dir, count, [...reads, clean], head);
    expect(summary).toContain("3/3");
    expect(summary).toContain(head.slice(0, 12));
    expect(summary).toContain("Read × 3");
    expect(summary).toContain("A stale write");
    expect(summary).not.toContain("Évidence");
  });

  test("a missing, failed, partial or unrelated read cannot count", () => {
    const [call, reply] = read(dir, 1);
    const result = reply.message.content[0];
    const fail = { type: "user", message: { content: [{ ...result, is_error: true }] } };
    const partial = {
      type: "user",
      message: { content: [{ ...result, content: result.content.slice(0, 100) }] },
    };
    for (const invalid of [
      [],
      [call],
      [reply],
      [call, fail],
      [call, partial],
      [...read(dir, 1, 200)],
      [...read(dir, 2)],
    ]) {
      const events = [...reads.slice(2), ...invalid, clean];
      expect(missingParts(dir, count, events)).toEqual(["1.patch"]);
      expect(() => verify(dir, count, events, head)).toThrow("1.patch");
    }
  });

  test("an incomplete result, or one without checks, fails even with every patch read", () => {
    expect(() => verify(dir, count, reads, head)).toThrow("incomplete");
    for (const result of [{ complete: false }, { checks: [] }, { checks: [" "] }]) {
      const report = { type: "result", structured_output: { ...clean.structured_output, ...result } };
      expect(() => verify(dir, count, [...reads, report], head)).toThrow("incomplete");
    }
  });

  test("incomplete reviews expose only known tool counts", () => {
    const permission_denials = [
      { tool_name: "Bash", tool_input: { command: "secret" } },
      { tool_name: "private" },
    ];
    const failure = { type: "result", permission_denials };
    expect(toolStats([...reads, failure])).toBe("Read × 3, Bash × 0 (1 denied)");
    expect(() => verify(dir, count, [...reads, failure], head)).toThrow("1 denied");
  });

  test("a failed check names the blocker without printing the transcript or running log directives", () => {
    const report = {
      type: "result",
      structured_output: {
        complete: false,
        checks: ["private"],
        blocker: "Cannot list feedback.\n::warning::##[test]",
      },
    };
    expect(() => verify(dir, count, [...reads, report], head)).toThrow(
      "Cannot list feedback. : :warning: :## [test] Read × 3",
    );
  });

  test("checks are plain text in the job summary", () => {
    const response = {
      type: "result",
      structured_output: { complete: true, checks: ["</li> @user"] },
    };
    const summary = verify(dir, count, [...reads, response], head);
    expect(summary).toContain("&lt;/li&gt;");
    expect(summary).not.toContain("@user");
  });
});
