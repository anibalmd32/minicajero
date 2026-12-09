import tailwindcss from "@tailwindcss/vite";
import { defineConfig } from "astro/config";

const API_TARGET = "http://127.0.0.1:4100";

export default defineConfig({
  output: "static",
  devToolbar: { enabled: false },
  server: { port: 4321, host: "127.0.0.1" },
  vite: {
    plugins: [tailwindcss()],
    server: {
      proxy: {
        "/api": { target: API_TARGET, changeOrigin: true, ws: true },
      },
    },
  },
});
