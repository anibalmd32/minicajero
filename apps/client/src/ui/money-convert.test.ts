import { describe, expect, test } from "bun:test";
import { usdToBsCents } from "./money-convert";

describe("conversión de USD a Bs", () => {
  test("convierte centavos USD a céntimos Bs con la tasa", () => {
    expect(usdToBsCents(1000, 888.891)).toBe(888891);
    expect(usdToBsCents(0, 36.5)).toBe(0);
  });

  test("redondea la mitad exacta hacia arriba, sin error de coma flotante", () => {
    expect(Math.round(30 * 32.05)).toBe(961);
    expect(usdToBsCents(30, 32.05)).toBe(962);
    expect(usdToBsCents(1, 36.125)).toBe(36);
  });

  test("redondea los negativos alejándose de cero", () => {
    expect(usdToBsCents(-2, 0.25)).toBe(-1);
  });

  test("usa los 4 decimales de la tasa y admite montos grandes", () => {
    expect(usdToBsCents(10 ** 10, 1234.5678)).toBe(12_345_678_000_000);
  });

  test("devuelve NaN si la tasa o el monto no son válidos", () => {
    expect(usdToBsCents(100, 0)).toBeNaN();
    expect(usdToBsCents(100, -1)).toBeNaN();
    expect(usdToBsCents(100, Number.NaN)).toBeNaN();
    expect(usdToBsCents(10.5, 36)).toBeNaN();
  });
});
