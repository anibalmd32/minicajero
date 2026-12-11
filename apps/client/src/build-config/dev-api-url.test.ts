import { describe, expect, test } from "bun:test";
import { androidDevApiUrl, pickLanAddress } from "./dev-api-url";

describe("androidDevApiUrl", () => {
  test("en android dev apunta al servidor de Astro de la PC", () => {
    expect(androidDevApiUrl({ TAURI_ENV_PLATFORM: "android", TAURI_DEV_HOST: "192.168.1.20" })).toBe(
      "http://192.168.1.20:4321",
    );
  });

  test("respeta una PUBLIC_API_URL ya fijada y no toca otras plataformas", () => {
    const fixed = { TAURI_ENV_PLATFORM: "android", TAURI_DEV_HOST: "192.168.1.20", PUBLIC_API_URL: "https://x" };
    expect(androidDevApiUrl(fixed)).toBe("https://x");
    expect(androidDevApiUrl({ TAURI_ENV_PLATFORM: "windows", TAURI_DEV_HOST: "192.168.1.20" })).toBeUndefined();
    expect(androidDevApiUrl({})).toBeUndefined();
  });
});

describe("pickLanAddress", () => {
  const entry = (address: string, internal = false) => ({ address, family: "IPv4", internal });

  test("prefiere 192.168.x frente a VPN y redes virtuales", () => {
    const interfaces = {
      vpn: [entry("10.2.0.2")],
      wsl: [entry("172.22.16.1")],
      wifi: [entry("192.168.1.109"), { address: "fe80::1", family: "IPv6", internal: false }],
      loop: [entry("127.0.0.1", true)],
    };
    expect(pickLanAddress(interfaces)).toBe("192.168.1.109");
  });

  test("ignora direcciones públicas, de bucle y de CGNAT", () => {
    expect(pickLanAddress({ a: [entry("100.83.90.69"), entry("127.0.0.1", true)] })).toBeUndefined();
    expect(pickLanAddress({ a: [entry("10.0.0.5")], b: undefined })).toBe("10.0.0.5");
  });
});
