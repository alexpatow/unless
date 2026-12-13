import assert from "node:assert/strict";
import { resolve } from "node:path";
import { cases } from "../src/data/cases";

async function* lines(stream: ReadableStream<Uint8Array>) {
  let buffer = "";
  for await (const chunk of stream.pipeThrough(new TextDecoderStream())) {
    buffer += chunk;
    let end;
    while ((end = buffer.indexOf("\n")) >= 0) {
      yield JSON.parse(buffer.slice(0, end));
      buffer = buffer.slice(end + 1);
    }
  }
}

// Replay the published parameters through the real stdio server with a fresh graph for each story.
for (const { slug, steps, method } of cases) {
  const calls = steps.flatMap((step) => step.calls);
  assert(calls.some((c) => c.name === method), slug + " missing " + method);
  const messages = [
    {
      id: 0,
      method: "initialize",
      params: {
        protocolVersion: "2025-11-25",
        capabilities: {},
        clientInfo: { name: "unless-site", version: "1" },
      },
    },
    { method: "notifications/initialized" },
    ...calls.map((params, i) => ({ id: i + 1, method: "tools/call", params })),
  ];
  const child = Bun.spawn(["cargo", "run", "--quiet", "--locked", "-p", "unless-mcp"], {
    cwd: resolve(import.meta.dir, "../.."),
    env: { ...process.env, UNLESS_DB: ":memory:" },
    stdin: "pipe",
    stdout: "pipe",
    stderr: "inherit",
  });
  const replies = lines(child.stdout);
  const results = [];
  try {
    for (const message of messages) {
      child.stdin.write(JSON.stringify({ jsonrpc: "2.0", ...message }) + "\n");
      await child.stdin.flush();
      if (message.id === undefined) continue;
      const response = await replies.next();
      assert(!response.done, slug + " unexpected EOF");
      const { id, result, error } = response.value;
      assert.equal(id, message.id, slug);
      assert(!error, JSON.stringify(error));
      if (id === 0) continue;
      assert.equal(
        result.isError,
        false,
        slug + " " + calls[id - 1].name + " " + JSON.stringify(result.content),
      );
      results.push(result.structuredContent);
    }
  } finally {
    child.stdin.end();
  }
  assert.equal(await child.exited, 0, slug);
  const last = results.at(-1);
  if (slug === "uber" || slug === "orbit") {
    const loss = results[calls.findIndex((c) => c.name === "what_if_withdraw")];
    assert.equal(loss.to, "Unsupported");
    assert.equal(last.standing, "Supported");
    const archive = results[calls.findIndex((c) => c.name === "list_claims")];
    const records = archive.claims.map((c: { key: string }) => c.key);
    if (slug === "uber") {
      const pickup = archive.claims.find((c: { key: string }) => c.key === "uber.pickup");
      assert.match(pickup.text, /6\.6 minutes.*2012.*3\.8 minutes.*2014/);
      assert(!records.includes("uber.density"));
      assert(!records.includes("uber.bookings"));
      assert.equal(last.key, "uber.premium");
    } else {
      assert.deepEqual(records, ["orbit.compute", "orbit.link"]);
      assert.equal(last.key, "orbit.test");
    }
  } else if (slug === "ingenuity") {
    assert.deepEqual(
      last.changed.map((c: { claim: string }) => c.claim),
      ["mars.move", "mars.scout"],
    );
  } else if (slug === "cern") {
    assert.equal(last.to, "Supported");
    assert.equal(last.grounds_changed, true);
  } else if (slug === "netflix") {
    assert.equal(last.revision, 2);
    assert.equal(last.standing, "Supported");
  } else if (slug === "bicep2") {
    assert.equal(last.key, "sky.signal");
    assert.equal(last.standing, "Supported");
  }
  console.log(slug, calls.length, "MCP calls verified");
}
