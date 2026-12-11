import type { EntityChangedPayload } from "../../api/generated/EntityChangedPayload";
import type { CartLine } from "./cart";

/** Productos que la pantalla tiene a la vista: en el carrito y en los resultados. */
export type KnownProducts = { inCart: ReadonlySet<string>; inResults: ReadonlySet<string> };

/** Qué hacer ante `product.changed`. `research` repite la búsqueda: un producto nuevo puede coincidir. */
export type ProductLiveAction =
  | { kind: "none" }
  | { kind: "refresh"; id: string }
  | { kind: "removed"; id: string }
  | { kind: "research" };

const NONE: ProductLiveAction = { kind: "none" };

/** Producto con stock, como lo tienen los resultados. */
export type StockHolder = { id: string; stock: number };

/** Lo que tocó un `stock.moved`. */
export type StockApplied = { cart: boolean; results: boolean };

function isKnown(id: string, known: KnownProducts): boolean {
  return known.inCart.has(id) || known.inResults.has(id);
}

/** `product.changed`: vuelve a leer el producto a la vista, marca el borrado y repite la búsqueda si es nuevo. */
export function productChangeAction(change: EntityChangedPayload, known: KnownProducts): ProductLiveAction {
  if (change.action === "deleted") return isKnown(change.id, known) ? { kind: "removed", id: change.id } : NONE;
  if (change.action === "updated" && isKnown(change.id, known)) return { kind: "refresh", id: change.id };
  return { kind: "research" };
}

/**
 * `stock.moved`: fija el stock que trae el evento en la línea del carrito y en el resultado, sin pedir nada al
 * servidor. Usa el valor del evento, no una suma: aplicarlo dos veces deja lo mismo.
 */
export function applyStock(
  lines: CartLine[],
  results: StockHolder[],
  productId: string,
  stockAfter: number,
): StockApplied {
  const line = lines.find((entry) => entry.product_id === productId);
  if (line) line.stock = stockAfter;
  const result = results.find((entry) => entry.id === productId);
  if (result) result.stock = stockAfter;
  return { cart: line !== undefined, results: result !== undefined };
}
