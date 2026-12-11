import { describe, expect, test } from "bun:test";
import {
  barPercent,
  dayLabel,
  debtMeta,
  invoicesUrl,
  monthMeta,
  stockView,
  todayMeta,
  todayText,
} from "./dashboard-text";
import { setupSteps, showsSetup } from "./setup-steps";

describe("cifras del día como 1.x", () => {
  test("ventas de hoy y del mes", () => {
    expect(todayMeta(0)).toBe("Sin ventas todavía");
    expect(todayMeta(1)).toBe("1 factura");
    expect(
      monthMeta({ today: "2026-12-11", sales_month: { invoices: 12, total_usd_cents: 0, total_bs_cents: 0 } }),
    ).toBe("12 facturas en diciembre");
    expect(todayText("2026-12-11")).toBe("Viernes, 11 de diciembre");
  });

  test("deudas y stock", () => {
    expect(debtMeta({ total_usd_cents: 0, total_bs_cents: 0, debtors: 0, pending_invoices: 0 })).toBe("Nadie te debe");
    expect(debtMeta({ total_usd_cents: 9, total_bs_cents: 9, debtors: 2, pending_invoices: 3 })).toBe(
      "2 clientes · 3 facturas pendientes",
    );
    expect(stockView({ threshold: 5, low_stock: 0, out_of_stock: 0 })).toEqual({
      value: "0",
      text: "Todo bien surtido",
      meta: "Aviso con 5 unidades o menos",
    });
    expect(stockView({ threshold: 1, low_stock: 3, out_of_stock: 1 }).meta).toBe("1 agotado");
  });
});

describe("gráfica de ventas", () => {
  test("barras proporcionales con un mínimo visible", () => {
    expect(barPercent(0, 100)).toBe(0);
    expect(barPercent(1, 1000)).toBe(3);
    expect(barPercent(50, 100)).toBe(50);
  });

  test("hoy y el nombre del día", () => {
    const day = { date: "2026-12-07", invoices: 1, total_usd_cents: 1, total_bs_cents: 1 };
    expect(dayLabel(day, "2026-12-11")).toBe("Lun");
    expect(dayLabel({ ...day, date: "2026-12-11" }, "2026-12-11")).toBe("Hoy");
    expect(invoicesUrl("2026-12-11", "2026-12-11")).toBe("/facturas?desde=2026-12-11&hasta=2026-12-11");
  });
});

test("los pasos iniciales se ocultan al completarlos", () => {
  const setup = { products: 1, customers: 0, invoices: 0, business_configured: true, has_rate: true };
  expect(setupSteps(setup).map((step) => step.done)).toEqual([true, true, false]);
  expect(showsSetup(setup)).toBe(true);
  expect(showsSetup({ ...setup, invoices: 1 })).toBe(false);
});
