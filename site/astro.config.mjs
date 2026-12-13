import { defineConfig } from "astro/config";

export default defineConfig({
  output: "static",
  trailingSlash: "always",
  publicDir: "./.generated/public",
  redirects: { "/docs/": "/docs/why-unless/" },
});
