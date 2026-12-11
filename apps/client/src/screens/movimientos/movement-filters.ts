import type { StockReason } from "../../api/generated/StockReason";
import type { StockMovementBody } from "../../api/stock-movements";
import { businessDate } from "../../ui/business-day";
import { STOCK_REASONS } from "../../ui/stock-reasons";

/** Filtros de la lista de movimientos. Fechas `AAAA-MM-DD` en el día del negocio; vacío es «sin filtro». */
export type MovementFilters = {
  productId: string;
  reason: StockReason | "";
  deviceId: string;
  from: string;
  to: string;
};

/** Parámetros de la URL de cada filtro. */
export const FILTER_PARAMS: Record<keyof MovementFilters, string> = {
  productId: "producto",
  reason: "motivo",
  deviceId: "dispositivo",
  from: "desde",
  to: "hasta",
};

const DATE = /^\d{4}-\d{2}-\d{2}$/;

/** Sin filtros. */
export const NO_FILTERS: MovementFilters = { productId: "", reason: "", deviceId: "", from: "", to: "" };

/** Lee un motivo válido o vacío. */
export function parseReason(value: string): StockReason | "" {
  return (STOCK_REASONS as readonly string[]).includes(value) ? (value as StockReason) : "";
}

/** Lee los filtros de la consulta de la URL; descarta fechas mal escritas. */
export function filtersFromSearch(search: string): MovementFilters {
  const params = new URLSearchParams(search);
  const read = (key: keyof MovementFilters) => params.get(FILTER_PARAMS[key])?.trim() ?? "";
  const date = (key: "from" | "to") => (DATE.test(read(key)) ? read(key) : "");
  return {
    productId: read("productId"),
    reason: parseReason(read("reason")),
    deviceId: read("deviceId"),
    from: date("from"),
    to: date("to"),
  };
}

/**
 * Producto que se aplica al filtro desde el texto del campo: ninguno si está vacío, el de la sugerencia elegida, o
 * `null` si el texto no es ninguna sugerencia (no se filtra por un texto libre).
 */
export function productChoice(text: string, suggestedId: string | undefined): string | null {
  if (text === "") return "";
  return suggestedId ?? null;
}

/** Indica si hay algún filtro activo. */
export function hasFilters(filters: MovementFilters): boolean {
  return Object.values(filters).some((value) => value !== "");
}

/** Consulta de `GET /stock-movements`. */
export function filtersQuery(filters: MovementFilters) {
  return {
    product_id: filters.productId,
    reason: filters.reason,
    device_id: filters.deviceId,
    from: filters.from,
    to: filters.to,
  };
}

/** Indica si un movimiento que llega en vivo cumple los filtros activos, igual que el servidor. */
export function matchesFilters(movement: StockMovementBody, filters: MovementFilters): boolean {
  const day = businessDate(new Date(movement.created_at));
  return (
    (filters.productId === "" || movement.product_id === filters.productId) &&
    (filters.reason === "" || movement.reason === filters.reason) &&
    (filters.deviceId === "" || movement.device_id === filters.deviceId) &&
    (filters.from === "" || day >= filters.from) &&
    (filters.to === "" || day <= filters.to)
  );
}
