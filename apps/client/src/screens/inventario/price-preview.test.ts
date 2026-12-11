import { describe, expect, test } from "bun:test";
import { PRICE_DECIMALS_HINT, pricePreview, priceProblem } from "./price-preview";

describe("vista previa del precio", () => {
  test("calcula el equivalente en bolívares con enteros", () => {
    expect(pricePreview("0,30", 32.05).text).toBe("Equivale a Bs 9,62 (tasa 32,05 Bs por $).");
  });

  test("avisa si no hay tasa", () => {
    expect(pricePreview("10", null).text).toContain("Sin tasa del día");
  });

  test("señala los problemas del texto", () => {
    expect(priceProblem("1.050")).toBe(PRICE_DECIMALS_HINT);
    expect(priceProblem("12,555")).toContain("2 decimales");
    expect(priceProblem("abc")).toContain("monto válido");
    expect(priceProblem("2000000")).toContain("precio máximo");
    expect(priceProblem("")).toBeNull();
    expect(pricePreview("1.050", 36).problem).toBe(true);
  });
});
