import { ApiError } from "../../api/api-error";
import type { StockAdjustment } from "../../api/products";
import { unitsLabel } from "../../ui/number-input";

/** Operación del ajuste: sumar, restar o fijar. */
export type StockMode = "add" | "remove" | "set";

/** Etiqueta del campo de cantidad según la operación. */
export const QUANTITY_LABELS: Record<StockMode, string> = {
  add: "Cantidad a sumar",
  remove: "Cantidad a restar",
  set: "Nuevo stock",
};

/** Stock que queda tras el ajuste. */
export function resultingStock(mode: StockMode, current: number, quantity: number): number {
  if (mode === "add") return current + quantity;
  if (mode === "remove") return current - quantity;
  return quantity;
}

/** Cantidad máxima de un ajuste. Un número mayor suele ser un código de barras leído en el campo equivocado. */
export const MAX_ADJUSTMENT = 999_999;

/** Error de la cantidad, igual que 1.x más el tope por ajuste, o `null` si es válida. */
export function quantityError(mode: StockMode, current: number, quantity: number | null): string | null {
  if (quantity === null) return "Escribe la cantidad";
  if (Number.isNaN(quantity)) return "Debe ser un número entero, sin decimales";
  if (quantity > MAX_ADJUSTMENT)
    return `Como máximo ${unitsLabel(MAX_ADJUSTMENT)}. Revisa que no sea un código de barras`;
  if (mode === "set") {
    if (quantity < 0) return "Debe ser 0 o más";
    return quantity === current ? `El stock ya es ${unitsLabel(current)}` : null;
  }
  if (quantity <= 0) return "Debe ser mayor que 0";
  if (mode === "remove" && quantity > current) return `Como máximo puedes restar ${unitsLabel(current)}`;
  return null;
}

/** Cuerpo de `PATCH /products/:id/stock`. */
export function toAdjustment(mode: StockMode, quantity: number, reason: string): StockAdjustment {
  if (mode === "set") return { set: quantity, reason };
  return { delta: mode === "add" ? quantity : -quantity, reason };
}

/** Pasa los errores de `delta` o `set` del servidor al campo `quantity` del formulario. */
export function withQuantityField(error: unknown): unknown {
  if (!(error instanceof ApiError) || !error.hasFieldErrors) return error;
  const { delta, set, ...rest } = error.details;
  const quantity = delta ?? set;
  return new ApiError(error.status, error.message, quantity ? { ...rest, quantity } : rest, error.retryAfterSeconds);
}

/** Lee la operación elegida; cualquier otro valor es «sumar». */
export function stockMode(value: string | undefined): StockMode {
  return value === "remove" || value === "set" ? value : "add";
}
