import { describe, expect, test } from "bun:test";
import {
  caretAfterFormat,
  crockfordSymbols,
  formatActivationKey,
  formatLinkCode,
  linkCodeFromScan,
} from "./access-codes";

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

describe("formatActivationKey: pegar y editar", () => {
  const KEY = "MC-ABCDE-FGHJK-MNPQR-STVWX";

  test("la clave completa pegada detrás de un MC- ya escrito no duplica el prefijo", () => {
    expect(formatActivationKey(`MC-${KEY}`)).toBe(KEY);
    expect(formatActivationKey(`mc${KEY.toLowerCase()}`)).toBe(KEY);
    expect(formatActivationKey(`  ${KEY}\n`)).toBe(KEY);
  });

  test("una clave cuyos símbolos empiezan por MC se conserva", () => {
    expect(formatActivationKey("MC-MC123-45678-9ABCD-EFGHJ")).toBe("MC-MC123-45678-9ABCD-EFGHJ");
  });
});

describe("caretAfterFormat", () => {
  test("al escribir en medio, el cursor se queda donde se escribió", () => {
    expect(caretAfterFormat("MC-ABXCDE-FGHJK", 6, formatActivationKey)).toBe(6);
    expect(caretAfterFormat("MC-ABCDEX", 9, formatActivationKey)).toBe(10);
  });

  test("al pegar sin prefijo o borrar un guion, queda tras lo que tenía delante", () => {
    expect(caretAfterFormat("abcde", 5, formatActivationKey)).toBe(8);
    expect(caretAfterFormat("MC-ABCDEF", 8, formatActivationKey)).toBe(8);
    expect(caretAfterFormat("AB12CD", 2, formatLinkCode)).toBe(2);
  });
});

describe("linkCodeFromScan", () => {
  test("lee el código del enlace del QR o el código solo", () => {
    expect(linkCodeFromScan("https://app.minicajero.com/vincular#c=AB12CD34")).toBe("AB12-CD34");
    expect(linkCodeFromScan("ab12cd34")).toBe("AB12-CD34");
    expect(linkCodeFromScan("https://otro.sitio/#x=1")).toBe("");
  });
});
