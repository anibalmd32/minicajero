import { describe, expect, test } from "bun:test";
import {
  filtersFromSearch,
  filtersQuery,
  hasFilters,
  matchesFilters,
  NO_FILTERS,
  productChoice,
} from "./movement-filters";
import { movement } from "./movement-fixtures";

describe("filtros de movimientos", () => {
  test("lee la URL y descarta valores inválidos", () => {
    expect(filtersFromSearch("?producto=p1&motivo=sale&dispositivo=d1&desde=2026-12-01&hasta=ayer")).toEqual({
      productId: "p1",
      reason: "sale",
      deviceId: "d1",
      from: "2026-12-01",
      to: "",
    });
    expect(filtersFromSearch("?motivo=robo").reason).toBe("");
    expect(hasFilters(NO_FILTERS)).toBe(false);
  });
});

describe("filtros en la consulta y en vivo", () => {
  test("arma la consulta del servidor", () => {
    expect(filtersQuery({ ...NO_FILTERS, reason: "void" })).toMatchObject({ reason: "void", product_id: "" });
  });

  test("un movimiento en vivo entra solo si cumple todos los filtros", () => {
    const sale = movement();
    expect(matchesFilters(sale, NO_FILTERS)).toBe(true);
    expect(matchesFilters(sale, { ...NO_FILTERS, reason: "adjustment" })).toBe(false);
    expect(matchesFilters(sale, { ...NO_FILTERS, productId: "p2" })).toBe(false);
    expect(matchesFilters(sale, { ...NO_FILTERS, deviceId: "d1" })).toBe(true);
  });

  test("las fechas usan el día del negocio", () => {
    const lateNight = movement({ created_at: "2026-12-12T03:30:00Z" });
    expect(matchesFilters(lateNight, { ...NO_FILTERS, from: "2026-12-11", to: "2026-12-11" })).toBe(true);
    expect(matchesFilters(lateNight, { ...NO_FILTERS, from: "2026-12-12" })).toBe(false);
  });
});

describe("campo de producto", () => {
  test("vacío quita el filtro y una sugerencia elegida lo pone", () => {
    expect(productChoice("", undefined)).toBe("");
    expect(productChoice("Harina PAN 1 kg", "p7")).toBe("p7");
  });

  test("un texto que no es una sugerencia no filtra", () => {
    expect(productChoice("harina", undefined)).toBeNull();
  });
});
