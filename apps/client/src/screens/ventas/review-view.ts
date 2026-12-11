import { setText } from "../../ui/dom";
import { formatRate } from "../../ui/money";
import { currentRate, displayCurrency } from "../../ui/money-preferences";
import { setMoney } from "../../ui/money-slot";
import { unitsLabel } from "../../ui/number-input";
import type { ReceivedCurrency } from "./cart";
import { currentTotals } from "./cart-view";
import { describeChange } from "./change-due";
import type { SaleScreen } from "./sale-screen";

const CHANGE_TONES = { ok: "text-success", short: "text-error", error: "text-error", none: "" } as const;

function receivedCurrency(form: HTMLFormElement): ReceivedCurrency {
  const checked = form.querySelector<HTMLInputElement>('input[name="moneda_recibida"]:checked');
  return checked?.value === "VES" ? "VES" : "USD";
}

/** Pone la moneda de lo recibido en la principal de la pantalla. */
export function resetReceivedCurrency(form: HTMLFormElement): void {
  for (const input of form.querySelectorAll<HTMLInputElement>('input[name="moneda_recibida"]')) {
    input.checked = input.value === displayCurrency();
  }
}

/** Pinta el vuelto según lo recibido. */
export function renderChange(screen: SaleScreen): void {
  const { form, receivedInput, changeResult } = screen.elements;
  const view = describeChange(receivedInput.value, receivedCurrency(form), currentTotals(screen), currentRate());
  changeResult.textContent = view.text;
  changeResult.className = `min-h-5 text-sm font-semibold tabular-nums ${CHANGE_TONES[view.tone]}`;
  receivedInput.setAttribute("aria-invalid", String(view.tone === "error"));
}

function renderDebt(screen: SaleScreen, total: number): void {
  const { form } = screen.elements;
  const { customer, payment_type } = screen.state.sale.cart;
  const credit = payment_type === "credit" && customer !== null;
  for (const cell of form.querySelectorAll<HTMLElement>("[data-deuda]")) cell.classList.toggle("hidden", !credit);
  if (!credit) return;
  const before = form.querySelector<HTMLElement>("[data-deuda-antes]");
  const after = form.querySelector<HTMLElement>("[data-deuda-despues]");
  if (before) setMoney(before, customer.balance_usd_cents);
  if (after) setMoney(after, customer.balance_usd_cents + total);
}

/** Pinta la revisión: total, cliente, pago, productos, deuda y vuelto. */
export function renderReview(screen: SaleScreen): void {
  const { form } = screen.elements;
  const { cart } = screen.state.sale;
  const totals = currentTotals(screen);
  const rate = currentRate();
  const credit = cart.payment_type === "credit";
  const totalSlot = form.querySelector<HTMLElement>("[data-revision-total]");
  if (totalSlot) setMoney(totalSlot, totals.total_usd_cents, totals.total_bs_cents);
  setText(form, "[data-revision-etiqueta]", credit ? "Total a fiar" : "Total a cobrar");
  setText(form, "[data-revision-tasa]", rate === null ? "" : `Tasa: Bs ${formatRate(rate)} por $`);
  setText(
    form,
    "[data-revision-cliente]",
    cart.customer ? `${cart.customer.name} (${cart.customer.document})` : "Consumidor final",
  );
  setText(form, "[data-revision-pago]", credit ? "Fiado" : "Contado");
  setText(form, "[data-revision-productos]", `${cart.lines.length} distintos · ${unitsLabel(totals.units)}`);
  form.querySelector("[data-vuelto]")?.classList.toggle("hidden", credit);
  renderDebt(screen, totals.total_usd_cents);
  renderChange(screen);
}
