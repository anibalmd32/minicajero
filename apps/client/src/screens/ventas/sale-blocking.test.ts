import { expect, test } from "bun:test";
import { addProduct, emptyCart, updateLineProduct } from "./cart";
import { arroz } from "./cart/cart.test-support";
import { emptyMarks } from "./line-marks";
import { blockingReason, type ChargeContext, NO_RATE_REASON } from "./sale-blocking";

function ready(): ChargeContext {
  const cart = emptyCart();
  addProduct(cart, arroz);
  return { cart, marks: emptyMarks(), rate: 36.5, taxPercent: 16, settingsFailed: false, online: true };
}

test("se puede cobrar con productos, tasa, IVA y conexión", () => {
  expect(blockingReason(ready())).toBeNull();
});

test("sin productos, sin tasa o sin conexión no se cobra", () => {
  expect(blockingReason({ ...ready(), cart: emptyCart() })).toContain("Agrega al menos un producto");
  expect(blockingReason({ ...ready(), rate: null })).toBe(NO_RATE_REASON);
  expect(blockingReason({ ...ready(), online: false })).toContain("El carrito queda guardado");
});

test("una línea sin stock suficiente bloquea el cobro", () => {
  const context = ready();
  updateLineProduct(context.cart, { ...arroz, stock: 0 });
  expect(blockingReason(context)).toBe("Corrige los productos marcados en rojo.");
});

test("fiado exige cliente y el IVA debe estar cargado", () => {
  const context = ready();
  context.cart.payment_type = "credit";
  expect(blockingReason(context)).toBe("Falta elegir a quién se le fía.");
  expect(blockingReason({ ...ready(), taxPercent: null, settingsFailed: true })).toContain("No se pudo cargar el IVA");
});
