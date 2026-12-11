import { describe, expect, test } from "bun:test";
import { apiConnectSources, tauriCspOverride } from "./tauri-csp";

describe("apiConnectSources", () => {
  test("HTTPS abre https y wss del mismo host", () => {
    expect(apiConnectSources("https://api.minicajero.app/")).toEqual([
      "https://api.minicajero.app",
      "wss://api.minicajero.app",
    ]);
  });

  test("HTTP de desarrollo conserva el puerto", () => {
    expect(apiConnectSources("http://10.0.2.2:4100")).toEqual(["http://10.0.2.2:4100", "ws://10.0.2.2:4100"]);
  });

  test("sin API propia no añade nada", () => {
    expect(apiConnectSources(undefined)).toEqual([]);
    expect(apiConnectSources("ftp://x")).toEqual([]);
  });
});

describe("tauriCspOverride", () => {
  test("solo cambia connect-src y mantiene el IPC", () => {
    const csp = tauriCspOverride("https://api.minicajero.app").app.security.csp;
    expect(Object.keys(csp)).toEqual(["connect-src"]);
    expect(csp["connect-src"]).toBe(
      "'self' ipc: http://ipc.localhost https://api.minicajero.app wss://api.minicajero.app",
    );
  });
});
