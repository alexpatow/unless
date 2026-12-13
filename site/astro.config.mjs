import { defineConfig } from "astro/config";

export default defineConfig({
  site: "https://unless.alexpatow.com",
  output: "static",
  trailingSlash: "always",
  publicDir: "./.generated/public",
  redirects: { "/docs/": "/docs/why-unless/" },
});
