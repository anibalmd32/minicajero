import { describe, expect, test } from "bun:test";
import { formatBs, formatUsd, usdToBsCents } from "./money-format";

describe("formato de montos", () => {
  test("usa coma decimal y punto de miles", () => {
    expect(formatUsd(123456)).toBe("$ 1.234,56");
    expect(formatBs(888891)).toBe("Bs 8.888,91");
  });

  test("pone el signo antes del símbolo", () => {
    expect(formatUsd(-1050)).toBe("-$ 10,50");
  });

  test("muestra una raya si el monto no es un número", () => {
    expect(formatUsd(Number.NaN)).toBe("—");
  });

  test("convierte centavos USD a céntimos Bs con la tasa", () => {
    expect(usdToBsCents(1000, 888.891)).toBe(888891);
  });
});
