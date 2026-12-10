import { describe, expect, test } from "bun:test";
import { bsCentsOf, formatRate, moneyText } from "./money";

describe("bsCentsOf", () => {
  test("calcula con la tasa vigente con enteros", () => {
    expect(bsCentsOf(30, 32.05)).toBe(962);
  });

  test("respeta el snapshot de la factura aunque cambie la tasa", () => {
    expect(bsCentsOf(1000, 40, 36125)).toBe(36125);
  });

  test("sin tasa no inventa un monto", () => {
    expect(bsCentsOf(1000, null)).toBeNaN();
  });
});

describe("moneyText", () => {
  test("pone la moneda principal primero y la otra entre paréntesis", () => {
    expect(moneyText(1000, 888891, "USD")).toEqual({ primary: "$ 10,00", secondary: "(Bs 8.888,91)" });
    expect(moneyText(1000, 888891, "VES")).toEqual({ primary: "Bs 8.888,91", secondary: "($ 10,00)" });
  });

  test("sin tasa muestra un guion en Bs", () => {
    expect(moneyText(1000, Number.NaN, "USD").secondary).toBe("(—)");
  });
});

describe("formatRate", () => {
  test("usa coma decimal y hasta 4 decimales", () => {
    expect(formatRate(36.1235)).toBe("36,1235");
    expect(formatRate(888.89)).toBe("888,89");
    expect(formatRate(1234.5)).toBe("1.234,50");
  });
});
