import { type Cart, emptyCart, isBlankCart, parseStoredCart, type SaleInput } from "./cart";

/** Cobro enviado cuyo resultado aún no se conoce: se repite con la misma clave y el mismo cuerpo. */
export type PendingSale = { key: string; body: SaleInput };

/** Lo que se guarda por negocio: el carrito y, si lo hay, el cobro sin confirmar. */
export type StoredSale = { cart: Cart; pending: PendingSale | null };

/** Cómo terminó un intento de cobro. `unknown`: sin respuesta, la venta pudo registrarse o no. */
export type ChargeOutcome = "done" | "unknown" | "rejected";

const KEY_PATTERN = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;

/** Clave de `localStorage` del carrito de un negocio. */
export function saleStorageKey(businessId: string): string {
  return `mc.carrito.${businessId}`;
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function parsePending(value: unknown): PendingSale | null {
  if (!isRecord(value) || typeof value.key !== "string" || !KEY_PATTERN.test(value.key)) return null;
  const body = value.body;
  if (!isRecord(body) || !Array.isArray(body.items) || body.items.length === 0) return null;
  return { key: value.key, body: body as SaleInput };
}

function parseJson(raw: string | null): unknown {
  if (raw === null) return null;
  try {
    return JSON.parse(raw);
  } catch {
    return null;
  }
}

/** Interpreta lo guardado. Un dato dañado deja el carrito vacío y sin cobro pendiente. */
export function parseStoredSale(raw: string | null): StoredSale {
  const data = parseJson(raw);
  if (!isRecord(data)) return { cart: emptyCart(), pending: null };
  return { cart: parseStoredCart(JSON.stringify(data.cart ?? null)), pending: parsePending(data.pending) };
}

/** Texto a guardar, o `null` si no hay nada que recordar. */
export function serializeSale(sale: StoredSale): string | null {
  if (isBlankCart(sale.cart) && sale.pending === null) return null;
  return JSON.stringify(sale);
}

/**
 * Cobro a enviar. Si hay uno sin confirmar se repite tal cual, con su clave: el servidor devuelve la factura que
 * ya creó o, si nunca llegó, la crea una sola vez. Si no, uno nuevo con clave nueva.
 */
export function chargeRequest(sale: StoredSale, body: () => SaleInput, newKey: () => string): PendingSale {
  return sale.pending ?? { key: newKey(), body: body() };
}

/** Estado tras un intento: cobrada vacía el carrito; sin respuesta conserva la clave; rechazada la descarta. */
export function afterCharge(sale: StoredSale, request: PendingSale, outcome: ChargeOutcome): StoredSale {
  if (outcome === "done") return { cart: emptyCart(), pending: null };
  return { cart: sale.cart, pending: outcome === "unknown" ? request : null };
}

/** El operador cambió el carrito: la clave anterior ya no vale para esta venta. */
export function afterCartChange(sale: StoredSale): StoredSale {
  return sale.pending === null ? sale : { cart: sale.cart, pending: null };
}
