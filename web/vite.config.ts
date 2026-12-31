/*
** EPITECH PROJECT, 2026
** vite.config.ts
** File description:
** vite configuration
*/

import path from "node:path";

import tailwindcss from "@tailwindcss/vite";
import react from "@vitejs/plugin-react";
import { defineConfig } from "vitest/config";

// The API session cookie is SameSite=Lax and the API has no CORS layer, so the
// browser must talk to the API through the same origin: in dev, Vite proxies
// /api/* to the Axum server (the /api prefix is stripped).
const apiTarget = process.env.API_URL ?? "http://localhost:8080";

export default defineConfig({
  plugins: [react(), tailwindcss()],
  resolve: {
    alias: { "@": path.resolve(import.meta.dirname, "src") },
  },
  server: {
    proxy: {
      "/api": {
        target: apiTarget,
        ws: true,
        rewrite: (url) => url.replace(/^\/api/, ""),
      },
    },
  },
  test: {
    environment: "jsdom",
    setupFiles: ["./src/test/setup.ts"],
    css: true,
  },
});
