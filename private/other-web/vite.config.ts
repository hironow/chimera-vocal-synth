import { defineConfig } from "vite";

/**
 * The embedding example's own config, separate from the app's: it runs from the repo root
 * (`bunx vite --config private/other-web/vite.config.ts`), serves the example at a port of its
 * own, and copies only this example's public/data (the two dictionaries it fetches, with their
 * licence files) into the build — not the app's whole public/.
 */
export default defineConfig({
  root: "private/other-web",
  server: { host: "127.0.0.1", port: 5321, strictPort: true },
  preview: { host: "127.0.0.1", port: 5321, strictPort: true },
});
