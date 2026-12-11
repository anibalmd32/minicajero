import type { StockMovementBody } from "../../api/stock-movements";

/** Movimiento de prueba con valores por defecto. */
export function movement(overrides: Partial<StockMovementBody> = {}): StockMovementBody {
  return {
    id: "m1",
    product_id: "p1",
    product_name: "Arroz",
    delta: -1,
    stock_after: 9,
    reason: "sale",
    note: null,
    invoice_id: "f1",
    invoice_number: 128,
    device_id: "d1",
    device_name: "Caja",
    created_at: "2026-12-11T15:00:00Z",
    ...overrides,
  };
}
