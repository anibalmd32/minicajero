import type { StockMovedPayload } from "../api/generated/StockMovedPayload";
import { unitsLabel } from "./number-input";

const PREFERENCE_KEY = "mc.avisos-stock-bajo";
const MAX_AGE_MS = 60_000;

/** Indica si este dispositivo muestra los avisos de stock bajo. Activos por defecto. */
export function lowStockAlertsEnabled(): boolean {
  return typeof localStorage === "undefined" || localStorage.getItem(PREFERENCE_KEY) !== "no";
}

/** Guarda en este dispositivo si se muestran los avisos de stock bajo. */
export function setLowStockAlertsEnabled(enabled: boolean): void {
  localStorage.setItem(PREFERENCE_KEY, enabled ? "si" : "no");
}

/**
 * Aviso cuando un producto llega a 0 o baja del umbral con este movimiento; `null` si no lo cruza, si sube o si el
 * evento tiene más de un minuto (llegó al reconectar).
 */
export function lowStockAlert(moved: StockMovedPayload, threshold: number | null, ageMs: number): string | null {
  if (moved.delta >= 0 || ageMs > MAX_AGE_MS) return null;
  if (moved.stock_after === 0) return `Se agotó ${moved.product_name}`;
  const before = moved.stock_after - moved.delta;
  const crossed = threshold === null ? moved.low_stock : before > threshold && moved.stock_after <= threshold;
  return crossed && moved.low_stock
    ? `${moved.product_name} quedó con stock bajo: ${unitsLabel(moved.stock_after)}`
    : null;
}
