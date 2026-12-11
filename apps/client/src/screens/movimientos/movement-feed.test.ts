import { describe, expect, test } from "bun:test";
import type { StockMovedPayload } from "../../api/stock-movements";
import { arrivesOnTop, capMovements, mergeMovements, movementFromEvent, newMovementsLabel } from "./movement-feed";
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

describe("lista larga y entradas en vivo", () => {
  const at = (second: number) => `2026-12-11T15:00:${String(second).padStart(2, "0")}Z`;
  const five = [5, 4, 3, 2, 1].map((n) => movement({ id: `m${n}`, created_at: at(n) }));

  test("recorta a los más nuevos y «Cargar más» sigue desde el último que queda", () => {
    expect(capMovements(five, null, 3)).toEqual({ items: five.slice(0, 3), cursor: "m3" });
  });

  test("si cabe todo, no toca la lista ni el cursor del servidor", () => {
    expect(capMovements(five, "m1", 5)).toEqual({ items: five, cursor: "m1" });
  });

  test("lo que llega más nuevo que el primero va arriba; lo demás obliga a reordenar", () => {
    expect(arrivesOnTop(five, [movement({ id: "m6", created_at: at(6) })])).toBe(true);
    expect(arrivesOnTop(five, [movement({ id: "m0", created_at: at(0) })])).toBe(false);
    expect(arrivesOnTop([], [movement({ id: "m6", created_at: at(6) })])).toBe(true);
  });

  test("ordena por el instante, no por el texto de la fecha", () => {
    const shorter = movement({ id: "a", created_at: "2026-12-11T15:00:00.12345Z" });
    const longer = movement({ id: "b", created_at: "2026-12-11T15:00:00.123456Z" });
    const later = movement({ id: "c", created_at: "2026-12-11T15:00:00.2Z" });
    expect(mergeMovements([shorter], [later, longer]).map((m) => m.id)[0]).toBe("c");
  });
});
