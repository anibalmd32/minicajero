import type { ProductBody } from "../../api/generated/ProductBody";
import { flash } from "../../ui/flash";
import { moneyText } from "../../ui/money";
import { displayCurrency } from "../../ui/money-preferences";
import { formatInteger, unitsLabel } from "../../ui/number-input";
import { type AddResult, addUnits, quantityInCart } from "./cart";
import { currentTotals } from "./cart-view";
import { clearProductMarks } from "./line-marks";
import type { SaleScreen } from "./sale-screen";

type Refusal = Exclude<AddResult, "added">;

/** Por qué no se agregó un producto, en palabras del mostrador. */
export const ADD_MESSAGES: Record<Refusal, (product: ProductBody) => string> = {
  no_stock: (product) => `${product.name} no tiene stock.`,
  max_reached: (product) => `Ya están en la venta las ${unitsLabel(product.stock)} disponibles de ${product.name}.`,
  too_many_lines: () => "La venta llegó al máximo de productos distintos. Cóbrala y empieza otra.",
};

function addedStatus(screen: SaleScreen, product: ProductBody): string {
  const totals = currentTotals(screen);
  const total = moneyText(totals.total_usd_cents, totals.total_bs_cents ?? Number.NaN, displayCurrency()).primary;
  const units = formatInteger(quantityInCart(screen.state.sale.cart, product.id));
  return `Agregado: ${product.name} · cantidad ${units} · total ${total}`;
}

function flashLine(screen: SaleScreen, productId: string): void {
  window.requestAnimationFrame(() => {
    const item = screen.elements.lines.querySelector(`[data-id="${CSS.escape(productId)}"]`);
    if (item) {
      flash(item);
      item.scrollIntoView({ block: "nearest" });
    }
  });
}

/**
 * Agrega `units` unidades sin pasar del stock y lo anuncia en la línea de estado. Un producto desactivado no se
 * agrega. Devuelve el resultado del último intento.
 */
export function addToCart(screen: SaleScreen, product: ProductBody, units = 1): AddResult {
  if (!product.active) {
    screen.status(`${product.name} está desactivado: actívalo en Inventario para venderlo.`, "error");
    return "no_stock";
  }
  const { added, result } = addUnits(screen.state.sale.cart, product, units);
  if (added === 0) {
    screen.status(ADD_MESSAGES[result as Refusal](product), result === "no_stock" ? "error" : "warning");
    screen.renderResults();
    return result;
  }
  clearProductMarks(screen.state.marks, product.id);
  screen.cartChanged();
  flashLine(screen, product.id);
  if (result === "added") screen.status(addedStatus(screen, product), "success");
  else
    screen.status(
      `Solo se agregaron ${formatInteger(added)} de ${formatInteger(units)}. ${ADD_MESSAGES[result](product)}`,
      "warning",
    );
  return "added";
}
