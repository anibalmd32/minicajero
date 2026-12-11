import { describe, expect, test } from "bun:test";
import type { StockMovedPayload } from "../api/generated/StockMovedPayload";
import { lowStockAlert, lowStockDigest } from "./low-stock-alert";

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

  test("sin umbral conocido no avisa de un producto que ya estaba bajo, pero sí de uno agotado", () => {
    expect(lowStockAlert(moved(-1, 2, true), null, 0)).toBeNull();
    expect(lowStockAlert(moved(-2, 0, true), null, 0)).toContain("Se agotó");
  });
});

describe("lowStockDigest", () => {
  test("junta en un aviso los productos que bajaron a la vez", () => {
    expect(lowStockDigest(["Arroz", "Aceite"])).toBe("2 productos quedaron con poco stock: Arroz y Aceite");
    expect(lowStockDigest(["Arroz", "Aceite", "Azúcar"])).toBe(
      "3 productos quedaron con poco stock: Arroz, Aceite y Azúcar",
    );
  });

  test("con muchos nombra dos y cuenta el resto, sin repetir productos", () => {
    const names = ["Arroz", "Aceite", "Arroz", "Azúcar", "Harina"];
    expect(lowStockDigest(names)).toBe("4 productos quedaron con poco stock: Arroz, Aceite y 2 más");
  });
});
