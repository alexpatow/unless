import { resolve, sep } from "node:path";

const root = resolve(import.meta.dir, "dist");
const server = Bun.serve({
  hostname: "127.0.0.1",
  port: Number(process.env.PORT ?? 4321),
  async fetch(request) {
    const { pathname } = new URL(request.url);
    const path = resolve(root, "." + pathname, pathname.endsWith("/") ? "index.html" : "");
    if (path.startsWith(root + sep)) {
      const file = Bun.file(path);
      if (await file.exists()) return new Response(file, { headers: { "Cache-Control": "no-cache" } });
      if (await Bun.file(resolve(path, "index.html")).exists()) {
        return Response.redirect(new URL(pathname + "/", request.url));
      }
    }
    return new Response("Page not found", { status: 404 });
  },
});
console.log(`Unless  ${server.url}`);
