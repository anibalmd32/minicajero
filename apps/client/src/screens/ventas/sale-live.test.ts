import { describe, expect, test } from "bun:test";
import { addProduct, emptyCart, stockIssue } from "./cart";
import { arroz, firstLine } from "./cart/cart.test-support";
import { applyStock, type KnownProducts, productChangeAction } from "./sale-live";

const known: KnownProducts = { inCart: new Set(["a"]), inResults: new Set(["b"]) };

describe("product.changed", () => {
  test("un producto a la vista se vuelve a leer; uno nuevo repite la búsqueda", () => {
    expect(productChangeAction({ id: "a", action: "updated" }, known)).toEqual({ kind: "refresh", id: "a" });
    expect(productChangeAction({ id: "b", action: "updated" }, known)).toEqual({ kind: "refresh", id: "b" });
    expect(productChangeAction({ id: "z", action: "created" }, known)).toEqual({ kind: "research" });
    expect(productChangeAction({ id: "z", action: "updated" }, known)).toEqual({ kind: "research" });
  });

  test("un borrado solo importa si está a la vista", () => {
    expect(productChangeAction({ id: "a", action: "deleted" }, known)).toEqual({ kind: "removed", id: "a" });
    expect(productChangeAction({ id: "z", action: "deleted" }, known)).toEqual({ kind: "none" });
  });
});

describe("stock.moved", () => {
  test("otro dispositivo vende el último: el carrito lo ve agotado y no deja cobrar", () => {
    const cart = emptyCart();
    addProduct(cart, { ...arroz, stock: 1 });
    const results = [{ id: "2", stock: 1 }];
    expect(applyStock(cart.lines, results, "2", 0)).toEqual({ cart: true, results: true });
    expect(results[0]?.stock).toBe(0);
    expect(stockIssue(firstLine(cart))).toContain("Sin stock");
  });

  test("es idempotente y no toca lo que no está a la vista", () => {
    const cart = emptyCart();
    addProduct(cart, arroz);
    applyStock(cart.lines, [], "2", 4);
    applyStock(cart.lines, [], "2", 4);
    expect(firstLine(cart).stock).toBe(4);
    expect(applyStock(cart.lines, [], "z", 3)).toEqual({ cart: false, results: false });
  });
});
