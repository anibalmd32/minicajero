import { ApiError } from "../../api/api-error";
import { getProduct } from "../../api/products";
import { onEvent, onResync } from "../../realtime/bus";
import { matchesFilter } from "./product-filters";
import type { ProductForm } from "./product-form";
import type { ProductList } from "./product-list";
import { type ProductLiveAction, productChangeAction, stockMovedAction } from "./product-live";
import type { StockDialog } from "./stock-dialog";
import type { StockHistory } from "./stock-history";

/** Partes de la pantalla que reciben los cambios de otros dispositivos. */
export type LiveTargets = { list: ProductList; form: ProductForm; stock: StockDialog; history: StockHistory };

async function refreshRow(list: ProductList, id: string): Promise<void> {
  try {
    const product = await getProduct(id);
    const visible = list.visible();
    if (matchesFilter(product, visible.filter, visible.threshold)) list.replace(product);
    else await list.reload();
  } catch (error) {
    if (error instanceof ApiError && error.status === 404) await list.reload();
  }
}

function apply(list: ProductList, action: ProductLiveAction): void {
  if (action.kind !== "reload" && list.isLoading()) void list.reload();
  if (action.kind === "reload") void list.reload();
  if (action.kind === "refresh-row") void refreshRow(list, action.id);
  if (action.kind === "set-stock") list.setStock(action.id, action.stock, action.lowStock);
}

/** Mantiene el inventario y sus modales al día: el stock cambia a la vista en cuanto cambia en el servidor. */
export function bindInventoryRealtime(targets: LiveTargets): void {
  const { list, form, stock, history } = targets;
  onEvent("stock.moved", (moved) => {
    apply(list, stockMovedAction(moved, list.visible()));
    form.notifyStock(moved.product_id, moved.stock_after);
    stock.notifyStock(moved.product_id, moved.stock_after);
    history.notifyMoved(moved.product_id);
  });
  onEvent("product.changed", (change) => {
    form.notify(change);
    if (change.action === "deleted") stock.notifyDeleted(change.id);
    apply(list, productChangeAction(change, list.visible()));
  });
  onEvent("settings.changed", (change) => {
    if (change.changed.includes("low_stock_threshold")) void list.reload();
  });
  onEvent("data.imported", () => void list.reload());
  onResync(() => void list.reload());
}
