import { describe, expect, test } from "bun:test";
import { bsToUsdCents, percentOf, toCents, usdToBsCents } from "./money-convert";

describe("conversión de Bs a USD como el servidor", () => {
  test("convierte y redondea la mitad alejándose de cero", () => {
    expect(bsToUsdCents(10000, 40)).toBe(250);
    expect(bsToUsdCents(7500, 50)).toBe(150);
    expect(bsToUsdCents(1, 0.02)).toBe(50);
  });

  test("ida y vuelta con la tasa de un abono", () => {
    const rate = 36.5021;
    expect(bsToUsdCents(usdToBsCents(1000, rate), rate)).toBe(1000);
  });

  test("devuelve NaN con datos inválidos", () => {
    expect(bsToUsdCents(100, 0)).toBeNaN();
    expect(bsToUsdCents(1.5, 40)).toBeNaN();
  });
});

describe("porcentaje del IVA", () => {
  test("16 % de 1005 es 161, como 1.x", () => {
    expect(percentOf(1005, 16)).toBe(161);
    expect(percentOf(2706, 16)).toBe(433);
    expect(percentOf(98775, 16)).toBe(15804);
  });

  test("admite dos decimales y cero", () => {
    expect(percentOf(10000, 16.25)).toBe(1625);
    expect(percentOf(999, 0)).toBe(0);
  });

  test("rechaza porcentajes negativos", () => {
    expect(percentOf(100, -1)).toBeNaN();
  });
});

describe("monto a centavos", () => {
  test("sin error de coma flotante", () => {
    expect(toCents(10.5)).toBe(1050);
    expect(toCents(1.005)).toBe(101);
    expect(toCents(0.1 + 0.2)).toBe(30);
    expect(toCents(-2.5)).toBe(-250);
  });

  test("NaN con valores no finitos", () => {
    expect(toCents(Number.POSITIVE_INFINITY)).toBeNaN();
  });
});
