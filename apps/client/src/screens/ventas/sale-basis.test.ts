import { expect, test } from "bun:test";
import { addProduct, emptyCart, updateLineProduct } from "./cart";
import { harina } from "./cart/cart.test-support";
import { basisChanges, captureBasis, rateChange, taxChange } from "./sale-basis";

test("explica qué cambió: precio, tasa e IVA", () => {
  const cart = emptyCart();
  addProduct(cart, harina);
  const before = captureBasis(cart.lines, 36.5, 0);
  updateLineProduct(cart, { ...harina, price_usd_cents: 150 });
  const after = captureBasis(cart.lines, 40, 16);
  expect(basisChanges(before, after, cart.lines)).toEqual([
    "Harina: antes $ 1,25, ahora $ 1,50",
    "Tasa: antes Bs 36,50, ahora Bs 40,00 por $",
    "IVA: antes 0 %, ahora 16 %",
  ]);
});

test("sin cambios no dice nada", () => {
  expect(rateChange(36.5, 36.5)).toBeNull();
  expect(rateChange(null, 40)).toBeNull();
  expect(taxChange(16, 16)).toBeNull();
});
