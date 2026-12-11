import { describe, expect, test } from "bun:test";
import { ApiError, networkError, toApiError } from "../../api/api-error";
import { addProduct, emptyCart, removeLine } from "./cart";
import {
  afterCharge,
  chargeRequest,
  discardExpired,
  failedOutcome,
  isStaleWrite,
  PENDING_MAX_AGE_MS,
  parseStoredSale,
  pendingState,
  serializeSale,
} from "./sale-store";
import {
  arroz,
  body,
  chargedWithoutAnswer,
  fakeServer,
  harina,
  NOW,
  newId,
  reload,
  saleWith,
} from "./sale-store.test-support";

describe("una venta nunca se crea dos veces", () => {
  test("cobro sin respuesta, recarga y reintento: la misma clave devuelve la misma factura", () => {
    const server = fakeServer();
    const lost = chargedWithoutAnswer(server, harina, arroz);
    const sale = reload(lost.sale);
    const retry = chargeRequest(sale, body(sale), newId, NOW + 60_000);
    expect(retry).toEqual(lost.request);
    const done = afterCharge(sale, retry, server.post(retry, false), newId);
    expect(server.invoices()).toBe(1);
    expect(done.pending).toBeNull();
    expect(done.cart).toEqual(emptyCart());
    expect(done.id).not.toBe(sale.id);
  });

  test("quitar un producto con el cobro sin confirmar no suelta la clave: no nace una segunda factura", () => {
    const server = fakeServer();
    const { request, sale } = chargedWithoutAnswer(server, harina, arroz);
    removeLine(sale.cart, harina.id);
    const retry = chargeRequest(sale, body(sale), newId, NOW + 60_000);
    expect(retry).toEqual(request);
    server.post(retry, false);
    expect(server.invoices()).toBe(1);
  });

  test("agregar otro producto tampoco: se repite el cobro guardado, no uno nuevo", () => {
    const { request, sale } = chargedWithoutAnswer(fakeServer(), harina);
    addProduct(sale.cart, arroz);
    expect(chargeRequest(sale, body(sale), newId, NOW).body).toEqual(request.body);
  });
});

describe("cuándo se suelta la clave", () => {
  test("un rechazo del servidor la descarta y conserva el carrito", () => {
    const sale = saleWith(harina);
    const first = chargeRequest(sale, body(sale), newId, NOW);
    const after = afterCharge({ ...sale, pending: first }, first, "rejected", newId);
    expect(after.pending).toBeNull();
    expect(after.cart.lines).toHaveLength(1);
    expect(after.id).toBe(sale.id);
  });

  test("solo un rechazo claro (4xx) suelta la clave; lo demás se conserva", () => {
    expect(failedOutcome(toApiError(409, { error: "Sin stock" }))).toBe("rejected");
    expect(failedOutcome(toApiError(400, { error: "Revisa" }))).toBe("rejected");
    expect(failedOutcome(new ApiError(404, "No existe"))).toBe("rejected");
    expect(failedOutcome(networkError())).toBe("unknown");
    expect(failedOutcome(toApiError(409, { error: "en curso" }, "1"))).toBe("unknown");
    for (const status of [500, 502, 503, 504, 520, 429, 401]) {
      expect(failedOutcome(new ApiError(status, "x"))).toBe("unknown");
    }
    expect(failedOutcome(new TypeError("otra cosa"))).toBe("unknown");
  });
});

describe("cobro sin confirmar que ya no se puede comprobar", () => {
  test("pasado el margen de las 48 horas del servidor, no se repite: hay que revisarlo a mano", () => {
    const sale = saleWith(harina);
    const pending = chargeRequest(sale, body(sale), newId, NOW);
    const stored = { ...sale, pending };
    expect(pendingState(stored, NOW + 60_000)).toBe("check");
    expect(pendingState(stored, NOW + PENDING_MAX_AGE_MS + 1)).toBe("expired");
    expect(pendingState(sale, NOW)).toBe("none");
  });

  test("descartar solo vale para un cobro vencido", () => {
    const sale = saleWith(harina);
    const stored = { ...sale, pending: chargeRequest(sale, body(sale), newId, NOW) };
    expect(discardExpired(stored, NOW + 60_000).pending).not.toBeNull();
    expect(discardExpired(stored, NOW + PENDING_MAX_AGE_MS + 1).pending).toBeNull();
  });
});

describe("lo guardado", () => {
  test("la clave se guarda antes de enviar: una recarga a medio cobro la conserva con su fecha", () => {
    const sale = saleWith(harina);
    const request = chargeRequest(sale, body(sale), newId, NOW);
    const restored = reload({ ...sale, pending: request });
    expect(restored.pending).toEqual(request);
    expect(restored.id).toBe(sale.id);
  });

  test("un carrito vacío sin cobro pendiente conserva su id al guardarse", () => {
    const sale = { id: newId(), cart: emptyCart(), pending: null };
    expect(parseStoredSale(serializeSale(sale), newId).id).toBe(sale.id);
  });

  test("datos dañados o una clave que no es UUID se descartan", () => {
    expect(parseStoredSale("{roto", newId).pending).toBeNull();
    const raw = JSON.stringify({ cart: saleWith(harina).cart, pending: { key: "x", body: { items: [1] } } });
    expect(parseStoredSale(raw, newId).pending).toBeNull();
    expect(parseStoredSale(raw, newId).cart.lines).toHaveLength(1);
  });

  test("un cobro guardado sin fecha cuenta como vencido: no se repite a ciegas", () => {
    const sale = saleWith(harina);
    const { startedAt: _, ...undated } = chargeRequest(sale, body(sale), newId, NOW);
    const restored = parseStoredSale(JSON.stringify({ ...sale, pending: undated }), newId);
    expect(pendingState(restored, NOW)).toBe("expired");
  });
});

describe("escrituras anticuadas", () => {
  test("una venta vacía recién cobrada siempre se escribe, aunque cambie su id", () => {
    const completed = { id: newId(), cart: emptyCart(), pending: null };
    expect(isStaleWrite(completed, newId())).toBe(false);
  });

  test("una venta con contenido y otro id quedó atrás: no vuelve el carrito cobrado", () => {
    const stale = saleWith(harina);
    expect(isStaleWrite(stale, newId())).toBe(true);
    expect(isStaleWrite(stale, stale.id)).toBe(false);
    expect(isStaleWrite(stale, null)).toBe(false);
  });
});
