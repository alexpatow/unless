import { afterAll, describe, expect, test } from "bun:test";
import { readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { missingParts, prepare, previouslyReviewed, splitPatch, verify } from "./review";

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
  structured_output: { complete: true, checks: ["A stale write returns a conflict."], findings: [] },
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
      expect(part.split("\n").every((line) => [...line].length <= 1600)).toBe(true);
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
    const review = verify(dir, count, [...reads, clean], head);
    expect(review.comments).toHaveLength(0);
    expect(review.body).toContain("3 of 3");
    expect(review.body).toContain("A stale write");
    expect(review.body).not.toContain("Évidence");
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

  test("a mention or a comment by another bot cannot suppress the first review", () => {
    const earlier = (body: string) => JSON.stringify({ author: "claude[bot]", body });
    expect(previouslyReviewed(earlier("Explaining a function"))).toBe(false);
    expect(previouslyReviewed(earlier("## Code review\nNo issues found."))).toBe(true);
    expect(previouslyReviewed("")).toBe(false);
  });

  test("only the requested fields can become inline findings", () => {
    const finding = { path: "src/lib.rs", line: 8, body: "The second call loses the first member’s note." };
    const response = {
      type: "result",
      structured_output: {
        ...clean.structured_output,
        checks: ["</pre> @user"],
        findings: [{ ...finding, side: "LEFT" }],
      },
    };
    const review = verify(dir, count, [...reads, response], head);
    expect(review.comments).toEqual([finding]);
    expect(review.body).toContain("&lt;/pre&gt;");
    expect(review.body).not.toContain("@user");
    expect(previouslyReviewed(JSON.stringify({ author: "github-actions[bot]", body: review.body }))).toBe(
      true,
    );
    expect(previouslyReviewed(JSON.stringify({ author: "other", body: review.body }))).toBe(false);
  });
});
