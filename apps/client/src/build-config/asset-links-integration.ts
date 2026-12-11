import { mkdir, writeFile } from "node:fs/promises";
import type { AstroIntegration } from "astro";
import { assetLinks, certFingerprints } from "./asset-links";

/**
 * Publica `/.well-known/assetlinks.json` en el build de la web si hay `ANDROID_CERT_SHA256`: con él, Android
 * verifica que la app puede abrir los enlaces `https://<dominio>/vincular` de este dominio.
 */
export const assetLinksIntegration: AstroIntegration = {
  name: "minicajero-asset-links",
  hooks: {
    "astro:build:done": async ({ dir }) => {
      const fingerprints = certFingerprints(process.env.ANDROID_CERT_SHA256);
      if (fingerprints.length === 0) return;
      const folder = new URL(".well-known/", dir);
      await mkdir(folder, { recursive: true });
      await writeFile(new URL("assetlinks.json", folder), `${JSON.stringify(assetLinks(fingerprints), null, 2)}\n`);
    },
  },
};
