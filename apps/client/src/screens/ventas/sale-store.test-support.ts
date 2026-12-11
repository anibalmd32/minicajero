import type { SaleInput } from "./cart";
import { addProduct, emptyCart, toSaleInput } from "./cart";
import { arroz, harina } from "./cart/cart.test-support";
import {
  afterCharge,
  type ChargeOutcome,
  chargeRequest,
  type PendingSale,
  parseStoredSale,
  type StoredSale,
  serializeSale,
} from "./sale-store";

export const NOW = Date.parse("2026-12-11T15:00:00Z");

export function fakeServer() {
  const done = new Map<string, string>();
  return {
    invoices: () => done.size,
    post(request: PendingSale, connectionDrops: boolean): ChargeOutcome {
      if (!done.has(request.key)) done.set(request.key, `factura-${done.size + 1}`);
      return connectionDrops ? "unknown" : "done";
    },
  };
}

let ids = 0;
export const newId = () => `00000000-0000-4000-8000-${String(++ids).padStart(12, "0")}`;

export function saleWith(...products: (typeof harina)[]): StoredSale {
  const cart = emptyCart();
  for (const product of products) addProduct(cart, product);
  return { id: newId(), cart, pending: null };
}

export const body = (sale: StoredSale) => (): SaleInput => toSaleInput(sale.cart, 36.5, 0);
export const reload = (sale: StoredSale) => parseStoredSale(serializeSale(sale), newId);

export function chargedWithoutAnswer(server: ReturnType<typeof fakeServer>, ...products: (typeof harina)[]) {
  const sale = saleWith(...products);
  const request = chargeRequest(sale, body(sale), newId, NOW);
  return { request, sale: afterCharge(sale, request, server.post(request, true), newId) };
}

export { arroz, harina };
