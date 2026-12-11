import type { StockMovedPayload, StockMovementBody } from "../../api/stock-movements";

/** Movimiento a partir del evento `stock.moved` y la hora del libro de eventos. */
export function movementFromEvent(moved: StockMovedPayload, createdAt: string): StockMovementBody {
  const { movement_id: id, low_stock: _lowStock, ...rest } = moved;
  return { id, ...rest, created_at: createdAt };
}

function newestFirst(a: StockMovementBody, b: StockMovementBody): number {
  if (a.created_at !== b.created_at) return a.created_at < b.created_at ? 1 : -1;
  return a.id < b.id ? 1 : a.id > b.id ? -1 : 0;
}

/** Une movimientos sin repetir ninguno (mismo `id`), del más nuevo al más viejo. */
export function mergeMovements(
  current: readonly StockMovementBody[],
  incoming: readonly StockMovementBody[],
): StockMovementBody[] {
  const byId = new Map(current.map((movement) => [movement.id, movement]));
  for (const movement of incoming) byId.set(movement.id, movement);
  return [...byId.values()].sort(newestFirst);
}

/** Texto del botón de movimientos que esperan arriba: «1 movimiento nuevo», «3 movimientos nuevos». */
export function newMovementsLabel(count: number): string {
  return count === 1 ? "1 movimiento nuevo" : `${count} movimientos nuevos`;
}
