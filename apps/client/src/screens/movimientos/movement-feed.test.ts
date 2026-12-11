import { describe, expect, test } from "bun:test";
import type { StockMovedPayload } from "../../api/stock-movements";
import { mergeMovements, movementFromEvent, newMovementsLabel } from "./movement-feed";
import { movement } from "./movement-fixtures";

describe("lista de movimientos", () => {
  test("no repite un movimiento que llega dos veces", () => {
    const first = movement({ id: "a", created_at: "2026-12-11T15:00:00Z" });
    const merged = mergeMovements([first], [first, movement({ id: "b", created_at: "2026-12-11T15:01:00Z" })]);
    expect(merged.map((m) => m.id)).toEqual(["b", "a"]);
  });

  test("ordena del más nuevo al más viejo y desempata por id", () => {
    const same = "2026-12-11T15:00:00Z";
    const merged = mergeMovements([movement({ id: "a", created_at: same })], [movement({ id: "c", created_at: same })]);
    expect(merged.map((m) => m.id)).toEqual(["c", "a"]);
  });
});

describe("evento a movimiento", () => {
  test("convierte el evento en movimiento", () => {
    const moved: StockMovedPayload = {
      movement_id: "x",
      product_id: "p1",
      product_name: "Arroz",
      delta: 4,
      stock_after: 14,
      reason: "adjustment",
      note: "compra",
      invoice_id: null,
      invoice_number: null,
      device_id: "d1",
      device_name: "Caja",
      low_stock: false,
    };
    expect(movementFromEvent(moved, "2026-12-11T15:00:00Z")).toMatchObject({
      id: "x",
      delta: 4,
      created_at: "2026-12-11T15:00:00Z",
    });
    expect("low_stock" in movementFromEvent(moved, "t")).toBe(false);
  });
});

describe("botón de nuevos", () => {
  test("cuenta en singular y plural", () => {
    expect(newMovementsLabel(1)).toBe("1 movimiento nuevo");
    expect(newMovementsLabel(3)).toBe("3 movimientos nuevos");
  });
});
