import type { Dashboard } from "../../api/dashboard";
import { setText } from "../../ui/dom";
import { setMoney } from "../../ui/money-slot";
import { debtMeta, invoicesUrl, monthMeta, stockView, todayMeta } from "./dashboard-text";
import type { DashboardElements } from "./elements";

function amount(card: HTMLElement, usd: number, bs?: number | null): void {
  const slot = card.querySelector<HTMLElement>('[data-kpi="monto"]');
  if (slot) setMoney(slot, usd, bs);
}

/** Pinta las cuatro cifras: ventas de hoy y del mes (snapshot), deuda (tasa vigente) y stock bajo. */
export function renderKpis(elements: DashboardElements, data: Dashboard): void {
  amount(elements.today, data.sales_today.total_usd_cents, data.sales_today.total_bs_cents);
  setText(elements.today, '[data-kpi="detalle"]', todayMeta(data.sales_today.invoices));
  elements.today.href = invoicesUrl(data.today, data.today);
  amount(elements.month, data.sales_month.total_usd_cents, data.sales_month.total_bs_cents);
  setText(elements.month, '[data-kpi="detalle"]', monthMeta(data));
  elements.month.href = invoicesUrl(data.month_start, data.today);
  amount(elements.debt, data.receivables.total_usd_cents, data.receivables.total_bs_cents);
  elements.debt
    .querySelector('[data-kpi="monto"]')
    ?.classList.toggle("text-error", data.receivables.total_usd_cents > 0);
  setText(elements.debt, '[data-kpi="detalle"]', debtMeta(data.receivables));
  const stock = stockView(data.stock);
  setText(elements.stock, '[data-kpi="valor"]', stock.value);
  setText(elements.stock, '[data-kpi="texto"]', stock.text);
  setText(elements.stock, '[data-kpi="detalle"]', stock.meta);
  elements.stock.querySelector('[data-kpi="valor"]')?.classList.toggle("text-amber-text", data.stock.low_stock > 0);
}
