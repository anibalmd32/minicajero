import { describe, expect, test } from "bun:test";
import type { StockMovedPayload } from "../api/generated/StockMovedPayload";
import { lowStockAlert } from "./low-stock-alert";

const moved = (delta: number, stockAfter: number, lowStock: boolean): StockMovedPayload => ({
  movement_id: "m",
  product_id: "p",
  product_name: "Arroz",
  delta,
  stock_after: stockAfter,
  reason: "sale",
  note: null,
  invoice_id: null,
  invoice_number: null,
  device_id: null,
  device_name: null,
  low_stock: lowStock,
});

describe("aviso de stock bajo", () => {
  test("avisa al llegar a 0", () => {
    expect(lowStockAlert(moved(-2, 0, true), 5, 0)).toBe("Se agotó Arroz");
  });

  test("avisa solo al cruzar el umbral", () => {
    expect(lowStockAlert(moved(-2, 4, true), 5, 0)).toBe("Arroz quedó con stock bajo: 4 unidades");
    expect(lowStockAlert(moved(-1, 3, true), 5, 0)).toBeNull();
    expect(lowStockAlert(moved(-1, 9, false), 5, 0)).toBeNull();
  });

  test("calla con entradas y con eventos viejos", () => {
    expect(lowStockAlert(moved(3, 3, true), 5, 0)).toBeNull();
    expect(lowStockAlert(moved(-2, 0, true), 5, 120_000)).toBeNull();
  });

  test("sin umbral conocido usa la marca del servidor", () => {
    expect(lowStockAlert(moved(-1, 2, true), null, 0)).toContain("stock bajo");
  });
});
