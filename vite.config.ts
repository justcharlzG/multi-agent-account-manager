import { defineConfig } from "vite";

const host = process.env.TAURI_DEV_HOST;

// Local self-use build: the hotdist frontend loader (which fetched remote
// JS/CSS bundles from the author server) is removed; the bundled frontend
// is always used.
export default defineConfig({
  base: "./",
  clearScreen: false,
  plugins: [],
  server: {
    port: 1420,
    strictPort: true,
    host: host || false,
    hmr: host
      ? {
          protocol: "ws",
          host,
          port: 1421,
        }
      : undefined,
    watch: {
      ignored: ["**/src-tauri/**"],
    },
  },
});
