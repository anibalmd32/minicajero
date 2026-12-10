import { describe, expect, test } from "bun:test";
import { crockfordSymbols, formatActivationKey, formatLinkCode } from "./access-codes";

describe("crockfordSymbols", () => {
  test("normaliza igual que el servidor", () => {
    expect(crockfordSymbols(" mc-abo1l-xyz ")).toBe("MCAB011XYZ");
    expect(crockfordSymbols("ÁU*")).toBe("");
  });
});

describe("formatActivationKey", () => {
  test("agrupa la clave con su prefijo", () => {
    expect(formatActivationKey("abcde")).toBe("MC-ABCDE");
    expect(formatActivationKey("abcdefghjk")).toBe("MC-ABCDE-FGHJK");
    expect(formatActivationKey("MC-ABCDE-FGHJK-MNPQR-STVWX")).toBe("MC-ABCDE-FGHJK-MNPQR-STVWX");
  });

  test("acepta la clave pegada sin guiones y corta lo que sobra", () => {
    expect(formatActivationKey("mcabcdefghjkmnpqrstvwxyz")).toBe("MC-ABCDE-FGHJK-MNPQR-STVWX");
    expect(formatActivationKey("")).toBe("");
    expect(formatActivationKey("m")).toBe("M");
    expect(formatActivationKey("mc-")).toBe("MC-");
  });
});

describe("formatLinkCode", () => {
  test("agrupa de cuatro en cuatro", () => {
    expect(formatLinkCode("ab12cd34")).toBe("AB12-CD34");
    expect(formatLinkCode("ab1")).toBe("AB1");
    expect(formatLinkCode("ab12-cd34-zz")).toBe("AB12-CD34");
  });
});
