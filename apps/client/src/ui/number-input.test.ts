import { describe, expect, test } from "bun:test";
import {
  countDecimals,
  formatCentsInput,
  formatInteger,
  isAmbiguousThousands,
  numberForRequest,
  parseDecimalInput,
  parseIntegerInput,
  unitsLabel,
} from "./number-input";

describe("parseDecimalInput", () => {
  test("acepta coma o punto decimal y miles con punto si hay coma", () => {
    expect(parseDecimalInput("16,5")).toBe(16.5);
    expect(parseDecimalInput("16.5")).toBe(16.5);
    expect(parseDecimalInput("1.234,5")).toBe(1234.5);
    expect(parseDecimalInput(" 12 ")).toBe(12);
  });

  test("vacío es null y texto es NaN", () => {
    expect(parseDecimalInput("  ")).toBeNull();
    expect(parseDecimalInput("12a")).toBeNaN();
  });
});

describe("parseIntegerInput", () => {
  test("admite miles con punto y rechaza decimales", () => {
    expect(parseIntegerInput("1.250")).toBe(1250);
    expect(parseIntegerInput("7")).toBe(7);
    expect(parseIntegerInput("2,5")).toBeNaN();
    expect(parseIntegerInput("")).toBeNull();
  });
});

describe("ayudas", () => {
  test("detecta miles ambiguos", () => {
    expect(isAmbiguousThousands("1.050")).toBe(true);
    expect(isAmbiguousThousands("1,05")).toBe(false);
  });

  test("manda el texto al servidor si no se entendió", () => {
    expect(numberForRequest(Number.NaN, "abc")).toBe("abc");
    expect(numberForRequest(12.5, "12,5")).toBe(12.5);
    expect(numberForRequest(null, "")).toBeNull();
  });

  test("formatos", () => {
    expect(countDecimals(12.55)).toBe(2);
    expect(countDecimals(3)).toBe(0);
    expect(formatInteger(1250)).toBe("1.250");
    expect(formatCentsInput(1050)).toBe("10,50");
    expect(unitsLabel(1)).toBe("1 unidad");
    expect(unitsLabel(1250)).toBe("1.250 unidades");
  });
});
