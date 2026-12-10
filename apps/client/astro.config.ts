import tailwindcss from "@tailwindcss/vite";
import type { AstroIntegration } from "astro";
import { defineConfig } from "astro/config";

const API_TARGET = "http://127.0.0.1:4100";

const devSamples: AstroIntegration = {
  name: "minicajero-muestras",
  hooks: {
    "astro:config:setup": ({ command, injectRoute }) => {
      if (command !== "dev") return;
      injectRoute({ pattern: "/muestras", entrypoint: new URL("./src/dev/muestras.astro", import.meta.url) });
    },
  },
};

export default defineConfig({
  output: "static",
  devToolbar: { enabled: false },
  integrations: [devSamples],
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
