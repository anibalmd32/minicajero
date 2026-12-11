import { expect, test } from "bun:test";
import type { CartTotals } from "./cart";
import { describeChange, receivedCents } from "./change-due";

const totals: CartTotals = {
  units: 1,
  subtotal_usd_cents: 1250,
  tax_usd_cents: 0,
  total_usd_cents: 1250,
  subtotal_bs_cents: 62500,
  tax_bs_cents: 0,
  total_bs_cents: 62500,
};

test("vuelto en la moneda recibida con su equivalente, como 1.x", () => {
  expect(describeChange("20", "USD", totals, 50)).toEqual({ text: "Vuelto: $ 7,50 (Bs 375,00)", tone: "ok" });
  expect(describeChange("700", "VES", totals, 50)).toEqual({ text: "Vuelto: Bs 75,00 ($ 1,50)", tone: "ok" });
  expect(describeChange("12,50", "USD", totals, 50).text).toBe("Pago exacto: no hay vuelto.");
  expect(describeChange("10", "USD", totals, 50)).toEqual({ text: "Faltan $ 2,50 (Bs 125,00)", tone: "short" });
});

test("sin monto no dice nada; un monto ambiguo o inválido lo explica", () => {
  expect(describeChange("", "USD", totals, 50).tone).toBe("none");
  expect(receivedCents("1.050")).toContain("¿Mil o con decimales?");
  expect(describeChange("abc", "USD", totals, 50).tone).toBe("error");
  expect(receivedCents("1.050,50")).toBe(105050);
});
