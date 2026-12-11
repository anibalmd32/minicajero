import { describe, expect, test } from "bun:test";
import { ApiError } from "../../api/api-error";
import { quantityError, resultingStock, stockMode, toAdjustment, withQuantityField } from "./stock-math";

describe("ajuste de stock", () => {
  test("calcula el stock resultante", () => {
    expect(resultingStock("add", 10, 5)).toBe(15);
    expect(resultingStock("remove", 10, 4)).toBe(6);
    expect(resultingStock("set", 10, 3)).toBe(3);
  });

  test("valida la cantidad como 1.x", () => {
    expect(quantityError("add", 10, null)).toBe("Escribe la cantidad");
    expect(quantityError("add", 10, Number.NaN)).toContain("entero");
    expect(quantityError("add", 10, 0)).toBe("Debe ser mayor que 0");
    expect(quantityError("remove", 3, 4)).toBe("Como máximo puedes restar 3 unidades");
  });

  test("valida fijar el stock", () => {
    expect(quantityError("set", 7, 7)).toBe("El stock ya es 7 unidades");
    expect(quantityError("set", 7, -1)).toBe("Debe ser 0 o más");
    expect(quantityError("set", 7, 0)).toBeNull();
  });
});

describe("cuerpo y errores del ajuste", () => {
  test("arma el cuerpo de la API", () => {
    expect(toAdjustment("add", 5, "compra")).toEqual({ delta: 5, reason: "compra" });
    expect(toAdjustment("remove", 2, "")).toEqual({ delta: -2, reason: "" });
    expect(toAdjustment("set", 9, "conteo")).toEqual({ set: 9, reason: "conteo" });
  });

  test("lleva el error del servidor al campo de cantidad", () => {
    const error = withQuantityField(new ApiError(409, "No alcanza", { delta: "Solo hay 2" }));
    expect(error instanceof ApiError && error.details).toEqual({ quantity: "Solo hay 2" });
  });

  test("lee la operación", () => {
    expect(stockMode("remove")).toBe("remove");
    expect(stockMode("otra")).toBe("add");
  });
});
