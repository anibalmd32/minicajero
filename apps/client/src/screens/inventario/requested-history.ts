import { getProduct } from "../../api/products";
import { replaceUrlParams } from "../../ui/url-state";
import type { StockHistory } from "./stock-history";

/** Parámetro de la URL que abre el historial de un producto: `/inventario?producto=<id>`. */
export const PRODUCT_PARAM = "producto";

/** Abre el historial pedido en la URL (enlace desde Movimientos) y quita el parámetro. */
export async function openRequestedHistory(history: StockHistory): Promise<void> {
  const id = new URLSearchParams(window.location.search).get(PRODUCT_PARAM);
  if (!id) return;
  replaceUrlParams({ [PRODUCT_PARAM]: false });
  const product = await getProduct(id).catch(() => null);
  if (product) history.open(product);
}
