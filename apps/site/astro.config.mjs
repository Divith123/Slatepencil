import sitemap from "@astrojs/sitemap";
import { defineConfig } from "astro/config";

const site =
  process.env.PUBLIC_SITE_URL ??
  (process.env.NODE_ENV === "production"
    ? "https://www.slatepencil.byonedot.in"
    : "http://localhost:3001");

export default defineConfig({
  site,
  output: "static",
  devToolbar: { enabled: false },
  integrations: [sitemap()],
  server: { port: 3001 },
  build: { format: "directory" },
});
