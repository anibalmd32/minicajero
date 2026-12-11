import { expect, test } from "bun:test";
import { arroz, harina } from "./cart.test-support";
import { addProduct, emptyCart, setQuantity } from "./cart-lines";
import { computeTotals } from "./cart-totals";

/** `calculateSaleSnapshot` de 1.x y `calculate_sale_snapshot` del servidor con 3 Harina y 7 Arroz a 36,5025 e IVA 16 %. */
const SERVER_SNAPSHOT = {
  subtotal_usd_cents: 2706,
  tax_usd_cents: 433,
  total_usd_cents: 3139,
  subtotal_bs_cents: 98775,
  tax_bs_cents: 15804,
  total_bs_cents: 114579,
};

test("computeTotals coincide con el snapshot que calcula el servidor", () => {
  const cart = emptyCart();
  addProduct(cart, harina);
  addProduct(cart, arroz);
  setQuantity(cart, "1", 3);
  setQuantity(cart, "2", 7);
  const totals = computeTotals(cart.lines, 36.5025, 16);
  expect(totals).toEqual({ units: 10, ...SERVER_SNAPSHOT });
});

test("computeTotals sin tasa deja los Bs en null", () => {
  const cart = emptyCart();
  addProduct(cart, harina);
  expect(computeTotals(cart.lines, null, 0)).toMatchObject({ total_usd_cents: 125, total_bs_cents: null });
});
