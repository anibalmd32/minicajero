import { isServerReachable } from "../../api/server-status";
import { formatRate } from "../../ui/money";
import { currentRate } from "../../ui/money-preferences";
import { setMoney } from "../../ui/money-slot";
import { formatInteger, unitsLabel } from "../../ui/number-input";
import { computeTotals } from "./cart";
import { createCartLine, updateCartLine } from "./cart-line-row";
import { blockingReason } from "./sale-blocking";
import type { SaleScreen } from "./sale-screen";

const percentFormat = new Intl.NumberFormat("es-VE", { maximumFractionDigits: 2 });

function renderLines(screen: SaleScreen): void {
  const { lines, lineTemplate, empty } = screen.elements;
  const { cart } = screen.state.sale;
  const existing = new Map([...lines.children].map((item) => [(item as HTMLElement).dataset.id ?? "", item]));
  let previous: Element | null = null;
  for (const line of cart.lines) {
    const known = existing.get(line.product_id);
    existing.delete(line.product_id);
    const item = known instanceof HTMLElement ? known : createCartLine(lineTemplate, line, screen.state.marks);
    if (known instanceof HTMLElement) updateCartLine(known, line, screen.state.marks);
    const expected: Element | null = previous ? previous.nextElementSibling : lines.firstElementChild;
    if (expected !== item && previous) previous.after(item);
    else if (expected !== item) lines.prepend(item);
    previous = item;
  }
  for (const stale of existing.values()) stale.remove();
  empty.classList.toggle("hidden", cart.lines.length > 0);
}

/** Lo que hace falta para cobrar ahora, o el motivo por el que no se puede. */
export function currentBlockingReason(screen: SaleScreen): string | null {
  const { state } = screen;
  return blockingReason({
    cart: state.sale.cart,
    marks: state.marks,
    rate: currentRate(),
    taxPercent: state.taxPercent,
    settingsFailed: state.settingsFailed,
    online: navigator.onLine && isServerReachable(),
  });
}

/** Totales de la venta con la tasa y el IVA vigentes, igual que los calcula el servidor. */
export function currentTotals(screen: SaleScreen) {
  return computeTotals(screen.state.sale.cart.lines, currentRate(), screen.state.taxPercent ?? 0);
}

function renderTotals(screen: SaleScreen): void {
  const { elements, state } = screen;
  const totals = currentTotals(screen);
  const rate = currentRate();
  const money = (name: string) => elements.cart.querySelector<HTMLElement>(`[data-total="${name}"]`);
  const slots: [string, number, number | null][] = [
    ["subtotal", totals.subtotal_usd_cents, totals.subtotal_bs_cents],
    ["iva", totals.tax_usd_cents, totals.tax_bs_cents],
    ["total", totals.total_usd_cents, totals.total_bs_cents],
  ];
  for (const [name, usd, bs] of slots) {
    const slot = money(name);
    if (slot) setMoney(slot, usd, bs);
  }
  setMoney(elements.summaryTotal, totals.total_usd_cents, totals.total_bs_cents);
  elements.taxRow.classList.toggle("hidden", !state.taxPercent);
  elements.taxLabel.textContent = `IVA (${percentFormat.format(state.taxPercent ?? 0)} %)`;
  elements.rateUsed.textContent = rate === null ? "" : `Tasa: Bs ${formatRate(rate)} por $`;
  elements.count.textContent = formatInteger(totals.units);
  elements.count.classList.toggle("hidden", totals.units === 0);
  elements.summaryCount.textContent = totals.units === 0 ? "Sin productos" : unitsLabel(totals.units);
}

function renderChargeState(screen: SaleScreen): void {
  const { elements, state } = screen;
  const reason = currentBlockingReason(screen);
  elements.reason.textContent = reason ?? "";
  elements.chargeButton.disabled = reason !== null;
  elements.summaryCharge.disabled = reason !== null;
  elements.noRate.classList.toggle("hidden", currentRate() !== null);
  elements.pendingNotice.classList.toggle("hidden", state.sale.pending === null);
  elements.clearButton.disabled = state.sale.cart.lines.length === 0 && state.sale.cart.customer === null;
}

/** Pinta el carrito: líneas (en su sitio, sin perder el foco), totales y si se puede cobrar. */
export function renderCart(screen: SaleScreen): void {
  renderLines(screen);
  renderTotals(screen);
  renderChargeState(screen);
}
