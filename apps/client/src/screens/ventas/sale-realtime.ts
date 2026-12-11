import { onEvent, onResync } from "../../realtime/bus";
import { formatRate } from "../../ui/money";
import { currentRate, MONEY_CHANGE_EVENT } from "../../ui/money-preferences";
import { showToast } from "../../ui/toast";
import { taxChange } from "./sale-basis";
import { applyStock } from "./sale-live";
import { createProductRefresher } from "./sale-product-refresh";
import { refreshCartProducts, refreshCustomer, refreshSettings } from "./sale-refresh";
import type { SaleScreen } from "./sale-screen";
import type { SearchRequests } from "./search-request";

type BalancePayload = { customer_id: string | null; customer_balance_usd_cents: number | null };

function onBalance(screen: SaleScreen, payload: BalancePayload): void {
  const customer = screen.state.sale.cart.customer;
  if (!customer || payload.customer_id !== customer.id || payload.customer_balance_usd_cents === null) return;
  customer.balance_usd_cents = payload.customer_balance_usd_cents;
  screen.saved();
}

function watchRate(screen: SaleScreen, onChange: () => void): void {
  let last = currentRate();
  window.addEventListener(MONEY_CHANGE_EVENT, () => {
    const rate = currentRate();
    if (rate === last) return;
    const hadRate = last !== null;
    last = rate;
    screen.render();
    onChange();
    if (hadRate && rate !== null && screen.state.sale.cart.lines.length > 0) {
      showToast(`La tasa cambió a Bs ${formatRate(rate)} por $: los montos de la venta se recalcularon.`, "info");
    }
  });
}

function watchTax(screen: SaleScreen, onChange: () => void): void {
  onEvent("settings.changed", (change) => {
    if (!change.changed.includes("iva_percent")) return;
    const text = taxChange(screen.state.taxPercent, change.settings.iva_percent);
    screen.state.taxPercent = change.settings.iva_percent;
    screen.render();
    onChange();
    if (text && screen.state.sale.cart.lines.length > 0) showToast(`${text}. Los totales se recalcularon.`, "info");
  });
}

function reloadAll(screen: SaleScreen, search: SearchRequests): void {
  void refreshSettings(screen);
  void refreshCartProducts(screen);
  void refreshCustomer(screen);
  void search.run(screen.state.resultsQuery ?? "");
}

/**
 * Mantiene la venta al día con los demás dispositivos: stock y precios en resultados y carrito, tasa e IVA, y el
 * saldo del cliente elegido. Una ráfaga se junta por cuadro: ningún evento cuesta un redibujado completo.
 */
export function bindSaleRealtime(screen: SaleScreen, search: SearchRequests, reviewChanged: () => void): void {
  const products = createProductRefresher(screen, search, reviewChanged);
  onEvent("stock.moved", (moved) => {
    search.noteStock(moved.product_id, moved.stock_after);
    const applied = applyStock(screen.state.sale.cart.lines, screen.state.results, moved.product_id, moved.stock_after);
    if (applied.cart) screen.saved();
    if (applied.results) screen.renderResults();
  });
  onEvent("product.changed", (change) => products.notify(change));
  watchRate(screen, reviewChanged);
  watchTax(screen, reviewChanged);
  onEvent("customer.changed", (change) => {
    if (change.id === screen.state.sale.cart.customer?.id) void refreshCustomer(screen);
  });
  for (const type of ["invoice.created", "invoice.voided", "payment.created", "payment.deleted"] as const) {
    onEvent(type, (payload) => onBalance(screen, payload));
  }
  onEvent("data.imported", () => reloadAll(screen, search));
  onResync(() => reloadAll(screen, search));
}
