import { describe, expect, test } from "bun:test";
import { ApiError } from "../../api/api-error";
import { addProduct, emptyCart } from "./cart";
import { arroz, harina } from "./cart/cart.test-support";
import { classifySaleError } from "./sale-conflict";

const cart = emptyCart();
addProduct(cart, harina);
addProduct(cart, arroz);

describe("rechazos del cobro", () => {
  test("precio, tasa o IVA cambiados piden revisar y confirmar", () => {
    const error = new ApiError(409, "Los precios cambiaron", {
      "prices.1": "Harina: el precio cambió de $ 1,25 a $ 1,50",
      rate: "La tasa vigente ahora es Bs 40,00 por $",
    });
    expect(classifySaleError(error, cart.lines)).toEqual({
      kind: "stale",
      changes: ["Harina: el precio cambió de $ 1,25 a $ 1,50", "La tasa vigente ahora es Bs 40,00 por $"],
    });
  });

  test("stock insuficiente marca la línea del producto", () => {
    const error = new ApiError(409, "Stock insuficiente: Arroz (disponible 0)", {
      "products.2": "Arroz: disponible 0 unidades, solicitado 1 unidad",
    });
    const result = classifySaleError(error, cart.lines);
    expect(result.kind === "lines" && result.issues.get("2")).toContain("disponible 0");
  });
});

describe("rechazos por línea", () => {
  test("un error por posición se lleva a su producto", () => {
    const error = new ApiError(400, "Revisa los datos", { "items[1].quantity": "Debe ser un número entero" });
    const result = classifySaleError(error, cart.lines);
    expect(result.kind === "lines" && [...result.issues.keys()]).toEqual(["2"]);
  });

  test("cliente que ya no existe, venta sin tasa y lo demás", () => {
    const customer = new ApiError(400, "Revisa", { customer_id: "El cliente no existe" });
    expect(classifySaleError(customer, cart.lines)).toEqual({ kind: "customer", message: "El cliente no existe" });
    const noRate = new ApiError(409, "No hay tasa de cambio disponible: no se puede vender sin tasa.");
    expect(classifySaleError(noRate, cart.lines).kind).toBe("no-rate");
    expect(classifySaleError(new ApiError(0, "Sin conexión"), cart.lines).kind).toBe("other");
    expect(classifySaleError(new Error("x"), cart.lines).kind).toBe("other");
  });
});
