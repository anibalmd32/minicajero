import { describe, expect, test } from "bun:test";
import { isAndroidRelease, releaseApiUrlProblem } from "./release-api-url";

describe("releaseApiUrlProblem", () => {
  test("acepta una dirección HTTPS con o sin ruta", () => {
    expect(releaseApiUrlProblem("https://api.minicajero.app")).toBeNull();
    expect(releaseApiUrlProblem(" https://minicajero.app/ ")).toBeNull();
  });

  test("rechaza http://, vacía o inválida", () => {
    expect(releaseApiUrlProblem("http://192.168.1.10:4100")).toContain("https://");
    expect(releaseApiUrlProblem(undefined)).toContain("Falta PUBLIC_API_URL");
    expect(releaseApiUrlProblem("   ")).toContain("Falta PUBLIC_API_URL");
    expect(releaseApiUrlProblem("api.minicajero.app")).toContain("no es una dirección válida");
  });

  test("rechaza credenciales, consulta y fragmento", () => {
    expect(releaseApiUrlProblem("https://yo:clave@api.minicajero.app")).toContain("usuario");
    expect(releaseApiUrlProblem("https://api.minicajero.app?x=1")).toContain("consulta");
    expect(releaseApiUrlProblem("https://api.minicajero.app#a")).toContain("fragmento");
  });
});

describe("isAndroidRelease", () => {
  test("solo el build de Android sin depuración es una versión publicada", () => {
    expect(isAndroidRelease({ TAURI_ENV_PLATFORM: "android", TAURI_ENV_DEBUG: "false" })).toBe(true);
    expect(isAndroidRelease({ TAURI_ENV_PLATFORM: "android", TAURI_ENV_DEBUG: "true" })).toBe(false);
    expect(isAndroidRelease({ TAURI_ENV_PLATFORM: "windows", TAURI_ENV_DEBUG: "false" })).toBe(false);
    expect(isAndroidRelease({})).toBe(false);
  });
});
