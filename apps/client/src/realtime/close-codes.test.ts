import { describe, expect, test } from "bun:test";
import { closeAction } from "./close-codes";

describe("closeAction", () => {
  test("distingue los cierres que no se reintentan", () => {
    expect(closeAction(4001)).toBe("revoked");
    expect(closeAction(4003)).toBe("too-many");
    expect(closeAction(4005)).toBe("blocked");
  });

  test("reintenta los cierres de red, de protocolo o del servidor", () => {
    for (const code of [1000, 1006, 1011, 4004]) expect(closeAction(code)).toBe("retry");
  });

  test("4002 reintenta y además pide comprobar la sesión", () => {
    expect(closeAction(4002)).toBe("check-session");
  });
});
