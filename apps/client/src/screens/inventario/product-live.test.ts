import { describe, expect, test } from "bun:test";
import type { StockMovedPayload } from "../../api/products";
import type { ProductFilter } from "./product-filters";
import { productChangeAction, productEditNotice, stockMovedAction, type VisibleProducts } from "./product-live";

const visible = (filter: ProductFilter, active = true): VisibleProducts => ({
  ids: new Set(["a"]),
  filter,
  threshold: 5,
  isActive: () => active,
});

const moved = (productId: string, stockAfter: number): StockMovedPayload => ({
  movement_id: "m",
  product_id: productId,
  product_name: "Arroz",
  delta: -1,
  stock_after: stockAfter,
  reason: "sale",
  note: null,
  invoice_id: null,
  invoice_number: null,
  device_id: null,
  device_name: null,
  low_stock: stockAfter <= 5,
});

describe("stock.moved", () => {
  test("la fila visible toma el stock nuevo", () => {
    expect(stockMovedAction(moved("a", 3), visible("all"))).toEqual({
      kind: "set-stock",
      id: "a",
      stock: 3,
      lowStock: true,
    });
  });

  test("con «Todos», un producto fuera de la página no hace nada", () => {
    expect(stockMovedAction(moved("z", 3), visible("all"))).toEqual({ kind: "none" });
  });

  test("con «Stock bajo», quien sale del umbral se va y quien entra aparece", () => {
    expect(stockMovedAction(moved("a", 20), visible("low"))).toEqual({ kind: "reload" });
    expect(stockMovedAction(moved("z", 2), visible("low"))).toEqual({ kind: "reload" });
    expect(stockMovedAction(moved("a", 4), visible("low")).kind).toBe("set-stock");
    expect(stockMovedAction(moved("z", 9), visible("low"))).toEqual({ kind: "none" });
  });

  test("con «Sin stock», el que se repone se va y el que se agota entra", () => {
    expect(stockMovedAction(moved("a", 1), visible("out"))).toEqual({ kind: "reload" });
    expect(stockMovedAction(moved("z", 0), visible("out"))).toEqual({ kind: "reload" });
  });

  test("es idempotente", () => {
    expect(stockMovedAction(moved("a", 3), visible("all"))).toEqual(stockMovedAction(moved("a", 3), visible("all")));
  });
});

describe("product.changed", () => {
  test("relee la fila visible y recarga lo demás", () => {
    expect(productChangeAction({ id: "a", action: "updated" }, visible("all"))).toEqual({
      kind: "refresh-row",
      id: "a",
    });
    expect(productChangeAction({ id: "z", action: "created" }, visible("all"))).toEqual({ kind: "reload" });
  });

  test("avisa al modal del producto que se edita", () => {
    expect(productEditNotice({ id: "a", action: "updated" }, "a")).toContain("si guardas");
    expect(productEditNotice({ id: "a", action: "deleted" }, "a")).toContain("eliminó");
    expect(productEditNotice({ id: "a", action: "updated" }, "b")).toBeNull();
  });
});
