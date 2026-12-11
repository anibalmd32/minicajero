import type { StockMovedPayload, StockMovementBody } from "../../api/stock-movements";

/** Movimiento a partir del evento `stock.moved` y la hora del libro de eventos. */
export function movementFromEvent(moved: StockMovedPayload, createdAt: string): StockMovementBody {
  const { movement_id: id, low_stock: _lowStock, ...rest } = moved;
  return { id, ...rest, created_at: createdAt };
}

function newestFirst(a: StockMovementBody, b: StockMovementBody): number {
  const [aTime, bTime] = [Date.parse(a.created_at), Date.parse(b.created_at)];
  if (aTime !== bTime) return aTime < bTime ? 1 : -1;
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

/** Movimientos que la lista guarda en memoria y en pantalla. Los más viejos se vuelven a pedir con «Cargar más». */
export const MAX_MOVEMENTS_SHOWN = 300;

/**
 * Recorta la lista a los más nuevos. Si recorta, el cursor pasa a ser el último que queda, para que «Cargar más»
 * siga desde ahí (el servidor pagina a partir del `id` del último movimiento visto).
 */
export function capMovements(
  items: readonly StockMovementBody[],
  cursor: string | null,
  max = MAX_MOVEMENTS_SHOWN,
): { items: StockMovementBody[]; cursor: string | null } {
  if (items.length <= max) return { items: [...items], cursor };
  const kept = items.slice(0, max);
  return { items: kept, cursor: kept.at(-1)?.id ?? cursor };
}

/** Indica si todos los movimientos nuevos van antes del primero de la lista: se pueden insertar arriba sin redibujar. */
export function arrivesOnTop(current: readonly StockMovementBody[], incoming: readonly StockMovementBody[]): boolean {
  const first = current[0];
  return first === undefined || incoming.every((movement) => newestFirst(movement, first) < 0);
}

/** Texto del botón de movimientos que esperan arriba: «1 movimiento nuevo», «3 movimientos nuevos». */
export function newMovementsLabel(count: number): string {
  return count === 1 ? "1 movimiento nuevo" : `${count} movimientos nuevos`;
}
