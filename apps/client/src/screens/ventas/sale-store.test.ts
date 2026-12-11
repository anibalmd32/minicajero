import { describe, expect, test } from "bun:test";
import { addProduct, emptyCart, type SaleInput, toSaleInput } from "./cart";
import { arroz, harina } from "./cart/cart.test-support";
import {
  afterCartChange,
  afterCharge,
  type ChargeOutcome,
  chargeRequest,
  type PendingSale,
  parseStoredSale,
  type StoredSale,
  serializeSale,
} from "./sale-store";

function fakeServer() {
  const done = new Map<string, string>();
  let created = 0;
  return {
    created: () => created,
    post(request: PendingSale, connectionDrops: boolean): ChargeOutcome {
      if (!done.has(request.key)) done.set(request.key, `factura-${++created}`);
      return connectionDrops ? "unknown" : "done";
    },
  };
}

let keys = 0;
const newKey = () => `00000000-0000-4000-8000-${String(++keys).padStart(12, "0")}`;

function saleWith(...products: (typeof harina)[]): StoredSale {
  const cart = emptyCart();
  for (const product of products) addProduct(cart, product);
  return { cart, pending: null };
}

const body = (sale: StoredSale) => (): SaleInput => toSaleInput(sale.cart, 36.5, 0);

function reload(sale: StoredSale): StoredSale {
  return parseStoredSale(serializeSale(sale));
}

describe("una venta nunca se crea dos veces", () => {
  test("cobro sin respuesta, recarga y reintento: la misma clave devuelve la misma factura", () => {
    const server = fakeServer();
    let sale = saleWith(harina, arroz);
    const first = chargeRequest(sale, body(sale), newKey);
    sale = afterCharge(sale, first, server.post(first, true));
    sale = reload(sale);
    const retry = chargeRequest(sale, body(sale), newKey);
    expect(retry).toEqual(first);
    sale = afterCharge(sale, retry, server.post(retry, false));
    expect(server.created()).toBe(1);
    expect(sale).toEqual({ cart: emptyCart(), pending: null });
  });

  test("un cambio del carrito descarta la clave", () => {
    let sale = saleWith(harina);
    const first = chargeRequest(sale, body(sale), newKey);
    sale = afterCartChange(afterCharge(sale, first, "unknown"));
    addProduct(sale.cart, arroz);
    expect(chargeRequest(sale, body(sale), newKey).key).not.toBe(first.key);
  });
});

describe("la clave tras un rechazo o una recarga", () => {
  test("un rechazo del servidor descarta la clave y conserva el carrito", () => {
    const sale = saleWith(harina);
    const first = chargeRequest(sale, body(sale), newKey);
    const after = afterCharge(sale, first, "rejected");
    expect(after.pending).toBeNull();
    expect(after.cart.lines).toHaveLength(1);
  });

  test("la clave se guarda antes de enviar: una recarga a medio cobro la conserva", () => {
    const sale = saleWith(harina);
    const request = chargeRequest(sale, body(sale), newKey);
    expect(reload({ ...sale, pending: request }).pending).toEqual(request);
  });
});

describe("lo guardado", () => {
  test("un carrito vacío sin cobro pendiente no se guarda", () => {
    expect(serializeSale({ cart: emptyCart(), pending: null })).toBeNull();
  });

  test("datos dañados o una clave que no es UUID se descartan", () => {
    expect(parseStoredSale("{roto")).toEqual({ cart: emptyCart(), pending: null });
    const raw = JSON.stringify({ cart: saleWith(harina).cart, pending: { key: "x", body: { items: [1] } } });
    expect(parseStoredSale(raw).pending).toBeNull();
    expect(parseStoredSale(raw).cart.lines).toHaveLength(1);
  });
});
