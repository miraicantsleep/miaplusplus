import { defineConfig } from "vite";
import { sveltekit } from "@sveltejs/kit/vite";
import { phosphorIcons } from "./scripts/phosphor-icons.mjs";
import { readFileSync } from "node:fs";
import process from "node:process";

const host = process.env.TAURI_DEV_HOST;
const { version } = JSON.parse(readFileSync("./package.json", "utf8"));

// https://vite.dev/config/
export default defineConfig(() => ({
  plugins: [phosphorIcons(), sveltekit()],
  define: {
    __APP_VERSION__: JSON.stringify(version),
  },

  optimizeDeps: {
    // Prebundle dependencies reached through SvelteKit's lazy routes.
    include: [
      "@tauri-apps/api/core",
      "@tauri-apps/api/event",
      "@tauri-apps/plugin-opener",
      "bits-ui",
      "svelte-sonner",
    ],
  },

  build: {
    // The oldest web engines MIA++ runs in: Android's WebView by
    // static/engine-check.js, macOS by the version tauri.conf.json asks for.
    target: ["chrome111", "safari16.4"],
  },

  // Vite options tailored for Tauri development and only applied in `tauri dev` or `tauri build`
  //
  // 1. prevent Vite from obscuring rust errors
  clearScreen: false,
  // 2. tauri expects a fixed port, fail if that port is not available
  server: {
    port: 1420,
    strictPort: true,
    host: host || "127.0.0.1",
    hmr: host
      ? {
          protocol: "ws",
          host,
          port: 1421,
        }
      : undefined,
    watch: {
      // 3. tell Vite to ignore watching `src-tauri`
      ignored: ["**/src-tauri/**"],
    },
  },
}));
