import type { StockMovementBody } from "../../api/stock-movements";
import { businessDate } from "../../ui/business-day";

/** Resumen del día: unidades que entraron y salieron, y productos que quedaron con stock bajo. */
export type DaySummary = { unitsIn: number; unitsOut: number; lowStockProducts: number };

/**
 * Resume los movimientos del día `today`. Un producto cuenta como stock bajo si su último movimiento del día lo
 * dejó en el umbral o por debajo. Admite movimientos repetidos: cuenta cada `id` una vez.
 */
export function daySummary(movements: readonly StockMovementBody[], today: string, threshold: number): DaySummary {
  const seen = new Set<string>();
  const latest = new Map<string, StockMovementBody>();
  let unitsIn = 0;
  let unitsOut = 0;
  for (const movement of movements) {
    if (seen.has(movement.id) || businessDate(new Date(movement.created_at)) !== today) continue;
    seen.add(movement.id);
    if (movement.delta > 0) unitsIn += movement.delta;
    else unitsOut -= movement.delta;
    const previous = latest.get(movement.product_id);
    if (!previous || previous.created_at < movement.created_at) latest.set(movement.product_id, movement);
  }
  const lowStockProducts = [...latest.values()].filter((movement) => movement.stock_after <= threshold).length;
  return { unitsIn, unitsOut, lowStockProducts };
}
