import { describe, expect, test } from "bun:test";
import { usdToBsCents } from "../money-convert";
import { allocateFifo } from "./payment-fifo";
import { previewPayment, settleAmountCents } from "./payment-preview";

describe("previewPayment (tests de 1.x)", () => {
  test("abono parcial en USD: calcula los Bs y el saldo restante", () => {
    expect(previewPayment(400, "USD", 36.5, 1000)).toEqual({
      usd_cents: 400,
      bs_cents: 14600,
      remaining_usd_cents: 600,
      exceeds: false,
      settles: false,
    });
  });

  test("en Bs convierte a USD y avisa si supera el saldo", () => {
    expect(previewPayment(10000, "VES", 40, 1000)).toMatchObject({ usd_cents: 250, remaining_usd_cents: 750 });
    expect(previewPayment(50000, "VES", 40, 1000)).toMatchObject({ exceeds: true, remaining_usd_cents: 0 });
  });

  test("Saldar todo en Bs salda exacto aunque la conversión difiera en 1 centavo", () => {
    const rate = 36.5021;
    const bs = settleAmountCents(1000, "VES", rate);
    expect(bs).toBe(usdToBsCents(1000, rate));
    expect(previewPayment(bs, "VES", rate, 1000)).toMatchObject({ usd_cents: 1000, settles: true, exceeds: false });
    expect(previewPayment(bs + 22, "VES", rate, 1000)).toMatchObject({ usd_cents: 1000, settles: true });
  });

  test("en USD no se tolera exceder el saldo", () => {
    expect(previewPayment(1001, "USD", 36.5, 1000)).toMatchObject({ exceeds: true, settles: false });
  });
});

describe("reparto FIFO como el servidor", () => {
  const pending = [
    { id: "a", number: 3, balance_usd_cents: 500 },
    { id: "b", number: 5, balance_usd_cents: 1200 },
  ];

  test("en USD: la más antigua se salda primero y el resto va a la siguiente", () => {
    expect(allocateFifo(pending, { usd_cents: 800, bs_cents: 29200 }, "USD", 36.5)).toEqual([
      { id: "a", number: 3, usd_cents: 500, bs_cents: 18250, settles: true },
      { id: "b", number: 5, usd_cents: 300, bs_cents: 10950, settles: false },
    ]);
  });

  test("en Bs la última parte se queda con el resto: la suma es lo recibido", () => {
    const rate = 36.5021;
    const preview = previewPayment(30001, "VES", rate, 1700);
    const parts = allocateFifo(pending, preview, "VES", rate);
    expect(parts.reduce((sum, part) => sum + part.bs_cents, 0)).toBe(30001);
    expect(parts.reduce((sum, part) => sum + part.usd_cents, 0)).toBe(preview.usd_cents);
  });
});
