import { describe, expect, test } from "bun:test";
import { filterFlags, filtersFromSearch, matchesFilter, parseFilter, productEmptyState } from "./product-filters";

describe("filtros de inventario", () => {
  test("lee la URL como 1.x", () => {
    expect(filtersFromSearch("?q=arroz&filtro=bajo")).toEqual({ q: "arroz", filter: "low" });
    expect(filtersFromSearch("?filtro=otro")).toEqual({ q: "", filter: "all" });
    expect(parseFilter("inactive")).toBe("inactive");
    expect(parseFilter("agotados")).toBe("out");
  });

  test("stock bajo y sin stock solo miran activos", () => {
    expect(filterFlags("low")).toEqual({ active: true, low_stock: true });
    expect(filterFlags("out")).toEqual({ active: true, out_of_stock: true });
    expect(filterFlags("inactive")).toEqual({ active: false });
    expect(filterFlags("all")).toEqual({});
  });

  test("decide si un producto cumple el filtro", () => {
    expect(matchesFilter({ active: true, stock: 5 }, "low", 5)).toBe(true);
    expect(matchesFilter({ active: true, stock: 6 }, "low", 5)).toBe(false);
    expect(matchesFilter({ active: false, stock: 0 }, "out", 5)).toBe(false);
    expect(matchesFilter({ active: true, stock: 0 }, "out", 5)).toBe(true);
    expect(matchesFilter({ active: false, stock: 9 }, "inactive", 5)).toBe(true);
  });
});

describe("estado vacío del inventario", () => {
  test("distingue búsqueda, filtro y catálogo vacío", () => {
    expect(productEmptyState({ q: "café", filter: "out" }, 5).text).toContain("sin stock que coincidan con «café»");
    expect(productEmptyState({ q: "", filter: "low" }, 5)).toMatchObject({ does: "show-all" });
    expect(productEmptyState({ q: "", filter: "low" }, 5).text).toContain("5 unidades o menos");
    expect(productEmptyState({ q: "", filter: "all" }, 5).does).toBe("create");
  });
});
