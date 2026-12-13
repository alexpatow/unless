import { defineConfig } from "astro/config";

export default defineConfig({
  site: "https://unless.alexpatow.com",
  output: "static",
  trailingSlash: "always",
  publicDir: "./.generated/public",
  redirects: {
    "/api/unless/": "/docs/mcp/",
    "/docs/": "/docs/why-unless/",
    "/docs/model/": "/docs/technical-specs/",
    "/docs/release/": "/docs/claims-and-reasons/",
    "/docs/field-trials/": "/docs/discovery/",
    "/docs/designing-a-watch/": "/docs/watches/",
  },
});
