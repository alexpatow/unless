// A real stdio client shared by the examples and local playground.
import assert from "node:assert/strict";
import { resolve } from "node:path";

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

export async function connect(profile?: { db: string; access: string; member: string }) {
  const cmd = ["cargo", "run", "--quiet", "--locked", "-p", "unless-mcp"];
  if (profile) cmd.push("--", "--member", profile.member);
  const env = { ...process.env, UNLESS_DB: profile?.db ?? ":memory:", UNLESS_ACCESS: profile?.access };
  if (!profile) delete env.UNLESS_ACCESS;
  const child = Bun.spawn(cmd, {
    cwd: resolve(import.meta.dir, ".."),
    env,
    stdin: "pipe",
    stdout: "pipe",
    stderr: "inherit",
  });
  const replies = lines(child.stdout);
  let id = 0;
  let queue = Promise.resolve();
  function request(method: string, params?: unknown) {
    // Concurrent tabs may share a test identity. Keep its stream ordered.
    const response = queue.then(async () => {
      const msg = { jsonrpc: "2.0", method, id: ++id, params };
      child.stdin.write(JSON.stringify(msg) + "\n");
      await child.stdin.flush();
      const reply = await replies.next();
      assert(!reply.done, "MCP server stopped");
      assert.equal(reply.value.id, id);
      if (reply.value.error) throw new Error(reply.value.error.message);
      return reply.value.result;
    });
    queue = response.then(
      () => {},
      () => {},
    );
    return response;
  }
  async function close(interrupted = false) {
    await queue;
    if (child.exitCode === null) child.stdin.end();
    const exit = await child.exited;
    // In a terminal Ctrl+C can reach all three clients before the parent.
    if (!interrupted || ![130, 143].includes(exit)) assert.equal(exit, 0);
  }
  try {
    await request("initialize", {
      protocolVersion: "2025-11-25",
      capabilities: {},
      clientInfo: { name: "unless-examples", version: "1" },
    });
    child.stdin.write(JSON.stringify({ jsonrpc: "2.0", method: "notifications/initialized" }) + "\n");
    await child.stdin.flush();
  } catch (e) {
    child.kill();
    throw e;
  }
  return {
    close,
    tools: async () => (await request("tools/list", {})).tools,
    async call(name: string, args: unknown = {}) {
      const result = await request("tools/call", { name, arguments: args });
      if (result.isError) throw new Error(result.content?.[0]?.text ?? "Tool failed");
      return result.structuredContent;
    },
  };
}
