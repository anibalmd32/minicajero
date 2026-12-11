import { ApiError, isOutcomeUnknown } from "../../api/api-error";
import { type Cart, emptyCart, isBlankCart, parseStoredCart, type SaleInput } from "./cart";

/** Cobro enviado cuyo resultado aún no se conoce: se repite con la misma clave y el mismo cuerpo. */
export type PendingSale = { key: string; body: SaleInput; startedAt: number };

/**
 * Lo que se guarda por negocio: el carrito y, si lo hay, el cobro sin confirmar. `id` cambia con cada venta nueva:
 * así una pestaña que aún tiene en memoria una venta ya cobrada no la vuelve a escribir.
 */
export type StoredSale = { id: string; cart: Cart; pending: PendingSale | null };

/** Cómo terminó un intento de cobro. `unknown`: sin respuesta fiable, la venta pudo registrarse o no. */
export type ChargeOutcome = "done" | "unknown" | "rejected";

/** Qué hacer con el cobro sin confirmar: nada, comprobarlo, o revisar a mano porque el servidor ya olvidó la clave. */
export type PendingState = "none" | "check" | "expired";

/** El servidor guarda las claves 48 horas. Pasado este margen, repetir el cobro lo registraría otra vez. */
export const PENDING_MAX_AGE_MS = 47 * 60 * 60 * 1000;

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
  const startedAt = typeof value.startedAt === "number" && Number.isFinite(value.startedAt) ? value.startedAt : 0;
  return { key: value.key, body: body as SaleInput, startedAt };
}

function parseJson(raw: string | null): unknown {
  if (raw === null) return null;
  try {
    return JSON.parse(raw);
  } catch {
    return null;
  }
}

/** Venta vacía con identificador nuevo. */
export function newSale(newId: () => string): StoredSale {
  return { id: newId(), cart: emptyCart(), pending: null };
}

/** Identificador guardado tal cual, sin generar uno nuevo si falta: sirve para detectar una venta antigua. */
export function storedSaleId(raw: string | null): string | null {
  const data = parseJson(raw);
  return isRecord(data) && typeof data.id === "string" && data.id !== "" ? data.id : null;
}

/** Venta sin nada que recordar: carrito vacío y sin cobro pendiente. */
export function isBlankSale(sale: StoredSale): boolean {
  return isBlankCart(sale.cart) && sale.pending === null;
}

/**
 * ¿El guardado entrante quedó atrás y hay que adoptar el actual? Solo una venta con contenido con un identificador
 * distinto cuenta como anticuada: una venta vacía recién cobrada siempre se escribe, y no devuelve el carrito cobrado.
 */
export function isStaleWrite(incoming: StoredSale, storedId: string | null): boolean {
  return storedId !== null && storedId !== incoming.id && !isBlankSale(incoming);
}

/** Interpreta lo guardado. Un dato dañado deja el carrito vacío y sin cobro pendiente. */
export function parseStoredSale(raw: string | null, newId: () => string): StoredSale {
  const data = parseJson(raw);
  if (!isRecord(data)) return newSale(newId);
  return {
    id: typeof data.id === "string" && data.id !== "" ? data.id : newId(),
    cart: parseStoredCart(JSON.stringify(data.cart ?? null)),
    pending: parsePending(data.pending),
  };
}

/** Texto a guardar. El identificador se conserva aunque el carrito esté vacío: marca la venta actual. */
export function serializeSale(sale: StoredSale): string {
  return JSON.stringify(sale);
}

/** Estado del cobro sin confirmar según su edad. */
export function pendingState(sale: StoredSale, now: number): PendingState {
  if (sale.pending === null) return "none";
  return now - sale.pending.startedAt > PENDING_MAX_AGE_MS ? "expired" : "check";
}

/**
 * Cobro a enviar. Si hay uno sin confirmar se repite tal cual, con su clave: el servidor devuelve la factura que
 * ya creó o, si nunca llegó, la crea una sola vez. Si no, uno nuevo con clave nueva.
 */
export function chargeRequest(sale: StoredSale, body: () => SaleInput, newKey: () => string, now: number): PendingSale {
  return sale.pending ?? { key: newKey(), body: body(), startedAt: now };
}

/**
 * Resultado de un cobro que falló. Solo un rechazo claro del servidor (4xx) dice que la venta NO se registró. Sin
 * respuesta, con un error del servidor (5xx), con demasiadas peticiones (429) o con la sesión caída (401) no se
 * sabe: la clave se conserva para poder comprobarlo.
 */
export function failedOutcome(error: unknown): Exclude<ChargeOutcome, "done"> {
  if (!(error instanceof ApiError) || isOutcomeUnknown(error)) return "unknown";
  if (error.status >= 500 || error.status === 429 || error.status === 401) return "unknown";
  return "rejected";
}

/**
 * Estado tras un intento: cobrada empieza una venta nueva; sin respuesta conserva la clave; rechazada la descarta.
 * Es el único sitio donde se suelta la clave de un cobro: editar el carrito nunca la descarta.
 */
export function afterCharge(
  sale: StoredSale,
  request: PendingSale,
  outcome: ChargeOutcome,
  newId: () => string,
): StoredSale {
  if (outcome === "done") return newSale(newId);
  return { ...sale, pending: outcome === "unknown" ? request : null };
}

/** El operador revisó a mano un cobro que ya no se puede comprobar y decide seguir con la venta. */
export function discardExpired(sale: StoredSale, now: number): StoredSale {
  return pendingState(sale, now) === "expired" ? { ...sale, pending: null } : sale;
}
