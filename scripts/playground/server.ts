// Local exercise only. Nothing here runs in the hosted server or docs site.
import { resolve } from "node:path";
import { createFixture } from "./fixture";

const files = new Map([
  ["/", "index.html"],
  ["/playground.js", "playground.js"],
  ["/playground.css", "playground.css"],
  ["/mark.svg", "../../site/public/mark.svg"],
]);
const demo = await createFixture();
const tools = await demo.clients[0].tools();
const headers = {
  "cache-control": "no-store",
  "content-security-policy": "default-src 'self'; frame-ancestors 'none'; base-uri 'none'; object-src 'none'",
  "cross-origin-resource-policy": "same-origin",
  "referrer-policy": "no-referrer",
};
const reject = (status: number) => new Response(null, { status, headers });
const json = (value: unknown) => Response.json(value, { headers });
const hostname = "127.0.0.1";
const port = Number(process.env.UNLESS_DEMO_PORT ?? 4747);
try {
  const server = Bun.serve({
    hostname,
    port,
    maxRequestBodySize: 1024 * 1024,
    async fetch(req, server) {
      if (req.headers.get("host") !== server.url.host) return reject(403);
      const path = new URL(req.url).pathname;
      if (req.method === "GET") {
        if (path === "/fixture") return json({ members: demo.members, revision: demo.revision, tools });
        const file = files.get(path);
        if (!file) return reject(404);
        return new Response(Bun.file(resolve(import.meta.dir, file)), { headers });
      }
      if (req.method !== "POST" || path !== "/call") return reject(404);
      if (
        req.headers.get("origin") !== server.url.origin ||
        req.headers.get("content-type") !== "application/json"
      )
        return reject(403);
      try {
        const { member, name, args } = await req.json();
        if (
          !Number.isInteger(member) ||
          !demo.clients[member] ||
          !tools.some((t: { name: string }) => t.name === name)
        )
          return reject(400);
        return json({ result: await demo.clients[member].call(name, args) });
      } catch (error) {
        return json({ error: error instanceof Error ? error.message : "Invalid request" });
      }
    },
  });
  console.log(
    `Unless playground · ${server.url}\nThree local MCP clients · disposable data · Ctrl+C to stop`,
  );
  let closing = false;
  async function stop() {
    if (closing) return;
    closing = true;
    await server.stop(true);
    await demo.close(true);
    process.exit(0);
  }
  process.on("SIGINT", stop);
  process.on("SIGTERM", stop);
} catch (error) {
  await demo.close();
  throw error;
}
