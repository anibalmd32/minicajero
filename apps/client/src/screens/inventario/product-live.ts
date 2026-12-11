import type { EntityChangedPayload, StockMovedPayload } from "../../api/products";
import { matchesFilter, type ProductFilter } from "./product-filters";

/** Qué hace la lista ante un evento. */
export type ProductLiveAction =
  | { kind: "none" }
  | { kind: "set-stock"; id: string; stock: number; lowStock: boolean }
  | { kind: "refresh-row"; id: string }
  | { kind: "reload" };

/** Lo que la lista sabe de sí misma para decidir. */
export type VisibleProducts = {
  ids: ReadonlySet<string>;
  filter: ProductFilter;
  threshold: number;
  isActive: (id: string) => boolean;
};

const NONE: ProductLiveAction = { kind: "none" };
const RELOAD: ProductLiveAction = { kind: "reload" };

/**
 * `stock.moved`: la fila visible toma el stock nuevo en su sitio. Si con el stock nuevo el producto deja de cumplir
 * el filtro (o pasa a cumplirlo sin estar a la vista), se recarga la página visible en silencio.
 */
export function stockMovedAction(moved: StockMovedPayload, visible: VisibleProducts): ProductLiveAction {
  const isVisible = visible.ids.has(moved.product_id);
  if (visible.filter === "all" || visible.filter === "inactive") {
    return isVisible ? setStock(moved) : NONE;
  }
  const product = { active: isVisible ? visible.isActive(moved.product_id) : true, stock: moved.stock_after };
  const matches = matchesFilter(product, visible.filter, visible.threshold);
  if (matches !== isVisible) return RELOAD;
  return isVisible ? setStock(moved) : NONE;
}

function setStock(moved: StockMovedPayload): ProductLiveAction {
  return { kind: "set-stock", id: moved.product_id, stock: moved.stock_after, lowStock: moved.low_stock };
}

/** `product.changed`: la fila visible editada se vuelve a leer; el resto recarga la página visible. */
export function productChangeAction(change: EntityChangedPayload, visible: VisibleProducts): ProductLiveAction {
  if (change.action === "updated" && visible.ids.has(change.id)) return { kind: "refresh-row", id: change.id };
  return RELOAD;
}

/** Aviso del modal abierto sobre un producto que cambió en otro dispositivo, o `null`. */
export function productEditNotice(change: EntityChangedPayload, editingId: string | null): string | null {
  if (editingId === null || change.id !== editingId) return null;
  if (change.action === "deleted") return "Otro dispositivo eliminó este producto. Ya no se puede guardar.";
  if (change.action === "updated") {
    return "Otro dispositivo acaba de cambiar este producto. Lo que escribiste se mantiene; si guardas, quedan tus datos.";
  }
  return null;
}
