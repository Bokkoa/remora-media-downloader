import { defineConfig } from "vitest/config";
import { fileURLToPath, URL } from "node:url";

// Unit and component tests run in jsdom; real Tauri calls are never made.
export default defineConfig({
  resolve: {
    alias: { "@": fileURLToPath(new URL("./src", import.meta.url)) },
  },
  test: {
    environment: "jsdom",
    setupFiles: ["src/test/setup.ts"],
    include: ["src/**/*.test.{ts,tsx}"],
    // The contrast test reads the theme CSS as raw text.
    css: { include: [/styles\/index\.css/] },
  },
});
