import { expect, test } from "bun:test";
import { assetLinks, certFingerprints } from "./asset-links";

const PRINT = Array.from({ length: 32 }, () => "AB").join(":");

test("lee las huellas separadas por comas y en mayúsculas", () => {
  expect(certFingerprints(` ${PRINT.toLowerCase()} , ${PRINT}`)).toEqual([PRINT, PRINT]);
  expect(certFingerprints(undefined)).toEqual([]);
});

test("rechaza una huella mal formada", () => {
  expect(() => certFingerprints("AB:CD")).toThrow("no es una huella SHA-256 válida");
});

test("arma el archivo de Digital Asset Links para com.minicajero.app", () => {
  expect(assetLinks([PRINT])).toEqual([
    {
      relation: ["delegate_permission/common.handle_all_urls"],
      target: { namespace: "android_app", package_name: "com.minicajero.app", sha256_cert_fingerprints: [PRINT] },
    },
  ]);
});
