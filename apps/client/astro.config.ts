import tailwindcss from "@tailwindcss/vite";
import type { AstroIntegration } from "astro";
import { defineConfig } from "astro/config";
import { assetLinksIntegration } from "./src/build-config/asset-links-integration";
import { androidDevApiUrl } from "./src/build-config/dev-api-url";
import { isAndroidRelease, releaseApiUrlProblem } from "./src/build-config/release-api-url";

const API_TARGET = "http://127.0.0.1:4100";
const DEV_HOST = process.env.TAURI_DEV_HOST || "127.0.0.1";
const ANDROID_DEV_API_URL = androidDevApiUrl(process.env);
if (ANDROID_DEV_API_URL) process.env.PUBLIC_API_URL = ANDROID_DEV_API_URL;

const devSamples: AstroIntegration = {
  name: "minicajero-muestras",
  hooks: {
    "astro:config:setup": ({ command, injectRoute }) => {
      if (command !== "dev") return;
      injectRoute({ pattern: "/muestras", entrypoint: new URL("./src/dev/muestras.astro", import.meta.url) });
    },
  },
};

const releaseApiGuard: AstroIntegration = {
  name: "minicajero-api-publicada",
  hooks: {
    "astro:config:setup": ({ command }) => {
      if (command !== "build" || !isAndroidRelease(process.env)) return;
      const problem = releaseApiUrlProblem(process.env.PUBLIC_API_URL);
      if (problem) throw new Error(problem);
    },
  },
};

export default defineConfig({
  output: "static",
  devToolbar: { enabled: false },
  integrations: [devSamples, releaseApiGuard, assetLinksIntegration],
  server: { port: 4321, host: DEV_HOST },
  vite: {
    plugins: [tailwindcss()],
    server: {
      proxy: {
        "/api": { target: API_TARGET, changeOrigin: true, ws: true },
      },
    },
  },
});
