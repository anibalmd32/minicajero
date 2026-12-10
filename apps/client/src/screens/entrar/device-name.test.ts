import { describe, expect, test } from "bun:test";
import { suggestDeviceName } from "./device-name";

describe("suggestDeviceName", () => {
  test("propone un nombre según la plataforma", () => {
    expect(suggestDeviceName("windows", "")).toBe("Computadora de la caja");
    expect(suggestDeviceName("android", "")).toBe("Teléfono Android");
  });

  test("en la web distingue el teléfono de la computadora", () => {
    expect(suggestDeviceName("web", "Mozilla/5.0 (Linux; Android 15)")).toBe("Navegador del teléfono");
    expect(suggestDeviceName("web", "Mozilla/5.0 (Windows NT 10.0)")).toBe("Navegador de la computadora");
  });
});
