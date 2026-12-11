import { describe, expect, test } from "bun:test";
import { filtersFromSearch, filtersToParams, invoiceEmptyState, presetRange } from "./invoice-filters";

const id = "01a26697-f8ff-7f14-9419-766bc0519ea9";

describe("filtros de facturas en la URL", () => {
  test("lee los parámetros de 1.x", () => {
    expect(filtersFromSearch(`?q=12&estado=pendientes&cliente=${id}&desde=2026-12-01&hasta=2026-12-11`)).toEqual({
      q: "12",
      status: "pending",
      customerId: id,
      from: "2026-12-01",
      to: "2026-12-11",
    });
  });

  test("ignora lo inválido y ordena un rango invertido", () => {
    expect(filtersFromSearch("?estado=raras&cliente=12&desde=2026-13-45")).toEqual({
      q: "",
      status: null,
      customerId: null,
      from: "",
      to: "",
    });
    expect(filtersFromSearch("?desde=2026-12-11&hasta=2026-12-01")).toMatchObject({
      from: "2026-12-01",
      to: "2026-12-11",
    });
  });

  test("ida y vuelta a la URL", () => {
    const filters = filtersFromSearch(`?estado=anuladas&cliente=${id}`);
    expect(filtersToParams(filters)).toMatchObject({ estado: "anuladas", cliente: id, q: "" });
  });
});

describe("atajos de fecha en hora de Venezuela", () => {
  const now = new Date("2026-12-11T02:00:00Z");

  test("a las 10 p. m. del 10 de diciembre en Caracas, «hoy» es el 10", () => {
    expect(presetRange("today", now)).toEqual({ from: "2026-12-10", to: "2026-12-10" });
  });

  test("la semana empieza el lunes y el mes el día 1", () => {
    expect(presetRange("week", now)).toEqual({ from: "2026-12-07", to: "2026-12-10" });
    expect(presetRange("month", now)).toEqual({ from: "2026-12-01", to: "2026-12-10" });
  });
});

test("el vacío distingue «aún no hay» de «ningún resultado»", () => {
  expect(invoiceEmptyState(filtersFromSearch("")).clears).toBe(false);
  expect(invoiceEmptyState(filtersFromSearch("?q=99")).text).toContain("«99»");
});
