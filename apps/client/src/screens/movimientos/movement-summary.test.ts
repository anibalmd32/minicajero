import { describe, expect, test } from "bun:test";
import { movement } from "./movement-fixtures";
import { daySummary } from "./movement-summary";

describe("resumen del día", () => {
  test("suma entradas y salidas del día y cuenta cada movimiento una vez", () => {
    const sale = movement({ id: "a", delta: -3, stock_after: 7 });
    const purchase = movement({ id: "b", delta: 10, stock_after: 17, created_at: "2026-12-11T16:00:00Z" });
    const yesterday = movement({ id: "c", delta: -50, created_at: "2026-12-10T15:00:00Z" });
    expect(daySummary([sale, sale, purchase, yesterday], "2026-12-11", 5)).toEqual({
      unitsIn: 10,
      unitsOut: 3,
      lowStockProducts: 0,
    });
  });

  test("cuenta un producto en stock bajo según su último movimiento del día", () => {
    const low = movement({ id: "a", product_id: "p1", stock_after: 2, created_at: "2026-12-11T15:00:00Z" });
    const refill = movement({
      id: "b",
      product_id: "p1",
      stock_after: 20,
      delta: 18,
      created_at: "2026-12-11T17:00:00Z",
    });
    const other = movement({ id: "c", product_id: "p2", stock_after: 0 });
    expect(daySummary([refill, low, other], "2026-12-11", 5).lowStockProducts).toBe(1);
  });
});
