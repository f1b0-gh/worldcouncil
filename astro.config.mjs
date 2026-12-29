import { defineConfig } from "astro/config";
import { okfIntegration } from "@astrokjs/astro";

export default defineConfig({
  output: "static",
  publicDir: "./.generated/public",
  build: { inlineStylesheets: "always" },
  integrations: [okfIntegration({
    root: "./knowledge", presentation: "plain", strictLinks: true, search: false
  })]
});
