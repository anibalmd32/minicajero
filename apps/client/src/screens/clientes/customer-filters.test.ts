import { describe, expect, test } from "bun:test";
import { customerEmptyState, filtersFromSearch, hasFilters } from "./customer-filters";

describe("filtros de clientes", () => {
  test("lee la URL como 1.x", () => {
    expect(filtersFromSearch("?q=%20ana%20&deudores=1")).toEqual({ q: "ana", debtorsOnly: true });
    expect(filtersFromSearch("")).toEqual({ q: "", debtorsOnly: false });
  });

  test("hay filtros con texto o con solo deudores", () => {
    expect(hasFilters({ q: "", debtorsOnly: false })).toBe(false);
    expect(hasFilters({ q: "", debtorsOnly: true })).toBe(true);
  });
});

describe("estado vacío", () => {
  test("sin filtros invita a registrar", () => {
    const empty = customerEmptyState({ q: "", debtorsOnly: false });
    expect(empty.clears).toBe(false);
    expect(empty.action).toBe("Registrar el primer cliente");
  });

  test("con filtros ofrece quitarlos y nombra la búsqueda", () => {
    expect(customerEmptyState({ q: "", debtorsOnly: true }).text).toBe(
      "Nadie tiene saldo pendiente. Todos están al día.",
    );
    const empty = customerEmptyState({ q: "luis", debtorsOnly: true });
    expect(empty.clears).toBe(true);
    expect(empty.text).toContain("con saldo pendiente que coincidan con «luis»");
  });
});
