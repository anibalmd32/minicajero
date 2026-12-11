import type { DailySales, Dashboard } from "../../api/dashboard";
import { cloneTemplate, setText } from "../../ui/dom";
import { moneyText } from "../../ui/money";
import { displayCurrency } from "../../ui/money-preferences";
import { barPercent, dayLabel, invoicesUrl, plural, todayText } from "./dashboard-text";
import type { DashboardElements } from "./elements";

function amountText(usd: number, bs: number): string {
  return moneyText(usd, bs, displayCurrency()).primary;
}

function dayItem(template: HTMLTemplateElement, day: DailySales, max: number, today: string): HTMLLIElement {
  const item = cloneTemplate(template, HTMLLIElement);
  const link = item.querySelector<HTMLAnchorElement>("[data-enlace]");
  if (link) {
    link.href = invoicesUrl(day.date, day.date);
    const text = moneyText(day.total_usd_cents, day.total_bs_cents, displayCurrency());
    link.setAttribute(
      "aria-label",
      `${todayText(day.date)}: ${text.primary} ${text.secondary} · ${plural(day.invoices, "factura", "facturas")}`,
    );
  }
  setText(item, "[data-monto]", day.invoices === 0 ? "" : amountText(day.total_usd_cents, day.total_bs_cents));
  setText(item, "[data-dia]", dayLabel(day, today));
  item.querySelector("[data-dia]")?.classList.toggle("text-primary", day.date === today);
  item
    .querySelector<HTMLElement>("[data-barra]")
    ?.style.setProperty("height", `${barPercent(day.total_usd_cents, max)}%`);
  return item;
}

/** Barras de ventas por día con su total; enlazan a las facturas de ese día. */
export function renderChart(elements: DashboardElements, data: Dashboard): void {
  const days = data.sales_recent_days;
  const max = Math.max(0, ...days.map((day) => day.total_usd_cents));
  elements.chart.replaceChildren(...days.map((day) => dayItem(elements.dayTemplate, day, max, data.today)));
  elements.chartEmpty.classList.toggle("hidden", max > 0);
  const usd = days.reduce((sum, day) => sum + day.total_usd_cents, 0);
  const bs = days.reduce((sum, day) => sum + day.total_bs_cents, 0);
  const text = moneyText(usd, bs, displayCurrency());
  elements.chartTotal.textContent = max > 0 ? `Total: ${text.primary} ${text.secondary}` : "";
}
