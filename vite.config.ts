import { defineConfig } from "vite";

export default defineConfig({
  clearScreen: false,
  server: { port: 5173, strictPort: true },
  // Fonts stay as files because the app does not allow data: fonts.
  build: {
    target: ["chrome111", "safari15"],
    assetsInlineLimit: 0,
    rolldownOptions: { input: ["index.html", "info.html", "find.html"] },
  },
});
