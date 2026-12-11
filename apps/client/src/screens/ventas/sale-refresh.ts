import { ApiError } from "../../api/api-error";
import { getCustomer } from "../../api/customers";
import { getExchangeRate } from "../../api/exchange-rate";
import type { ProductBody } from "../../api/generated/ProductBody";
import { getProduct } from "../../api/products";
import { getSettings } from "../../api/settings";
import { setCurrentRate } from "../../ui/money-preferences";
import { showToast } from "../../ui/toast";
import { updateLineProduct } from "./cart";
import type { SaleScreen } from "./sale-screen";

const UNAVAILABLE = "Este producto está desactivado: quítalo de la venta.";
const DELETED = "Este producto ya no existe: quítalo de la venta.";

/** Vuelve a leer el IVA del negocio. */
export async function refreshSettings(screen: SaleScreen): Promise<void> {
  try {
    screen.state.taxPercent = (await getSettings()).iva_percent;
    screen.state.settingsFailed = false;
  } catch {
    screen.state.settingsFailed = screen.state.taxPercent === null;
  }
  screen.render();
}

/** Vuelve a leer la tasa vigente; la barra y los montos la siguen. */
export async function refreshRate(): Promise<void> {
  const overview = await getExchangeRate().catch(() => null);
  if (overview) setCurrentRate(overview.rate);
}

/** Lectura de un producto: el producto, `"gone"` si ya no existe o `null` si no se pudo leer. */
export async function fetchProduct(productId: string): Promise<ProductBody | "gone" | null> {
  try {
    return await getProduct(productId);
  } catch (error) {
    return error instanceof ApiError && error.status === 404 ? "gone" : null;
  }
}

/** Aplica a la línea lo leído: precio, stock y si sigue a la venta. */
export function applyLineProduct(screen: SaleScreen, productId: string, read: ProductBody | "gone" | null): void {
  const { marks, sale } = screen.state;
  if (read === null) return;
  marks.serverIssues.delete(productId);
  if (read === "gone") {
    marks.unavailable.set(productId, DELETED);
    return;
  }
  updateLineProduct(sale.cart, read);
  if (read.active) marks.unavailable.delete(productId);
  else marks.unavailable.set(productId, UNAVAILABLE);
}

/** Producto de una línea leído de nuevo. */
export async function refreshLineProduct(screen: SaleScreen, productId: string): Promise<void> {
  applyLineProduct(screen, productId, await fetchProduct(productId));
}

/** Vuelve a leer los productos del carrito (todos o los indicados) y guarda. */
export async function refreshCartProducts(screen: SaleScreen, ids?: string[]): Promise<void> {
  const targets = ids ?? screen.state.sale.cart.lines.map((line) => line.product_id);
  await Promise.all(targets.map((id) => refreshLineProduct(screen, id)));
  screen.saved();
}

/** Marca como borrado un producto del carrito. */
export function markDeleted(screen: SaleScreen, productId: string): void {
  screen.state.marks.unavailable.set(productId, DELETED);
  screen.render();
}

/** Vuelve a leer el cliente elegido: su saldo, o lo quita si ya no existe. */
export async function refreshCustomer(screen: SaleScreen): Promise<void> {
  const selected = screen.state.sale.cart.customer;
  if (!selected) return;
  try {
    const customer = await getCustomer(selected.id);
    if (screen.state.sale.cart.customer?.id !== selected.id) return;
    screen.state.sale.cart.customer = {
      ...selected,
      balance_usd_cents: customer.balance_usd_cents,
      document: customer.document,
    };
  } catch (error) {
    if (!(error instanceof ApiError && error.status === 404) || screen.state.sale.cart.customer?.id !== selected.id)
      return;
    screen.state.sale.cart.customer = null;
    showToast(`${selected.name} ya no existe: se quitó de la venta.`, "error");
  }
  screen.saved();
}
