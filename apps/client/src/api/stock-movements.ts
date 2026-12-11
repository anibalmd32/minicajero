import { api } from "./api";
import type { StockMovementFeed } from "./generated/StockMovementFeed";
import type { QueryParams } from "./query";

export type { StockMovedPayload } from "./generated/StockMovedPayload";
export type { StockMovementBody } from "./generated/StockMovementBody";
export type { StockMovementFeed } from "./generated/StockMovementFeed";
export type { StockReason } from "./generated/StockReason";

/** Movimientos del negocio con filtros y cursor: `cursor` es el `next_cursor` de la página anterior. */
export function listStockMovements(
  filters: QueryParams,
  cursor: string | null,
  limit: number,
): Promise<StockMovementFeed> {
  return api.get<StockMovementFeed>("/stock-movements", { ...filters, cursor, limit });
}
