import type { InvoiceSummaryBody } from "../../api/invoices";
import { formatDate, formatTime } from "../../ui/date-format";
import { cloneTemplate, setText } from "../../ui/dom";
import { fillStatusBadge, PAYMENT_TYPE_LABELS } from "../../ui/invoice-labels";
import { invoiceUrl } from "../../ui/links";
import { setMoney } from "../../ui/money-slot";

function slot(element: HTMLElement, selector: string): HTMLElement | null {
  return element.querySelector<HTMLElement>(selector);
}

function fillAmounts(element: HTMLElement, invoice: InvoiceSummaryBody): void {
  const total = slot(element, "[data-total]");
  if (total) {
    setMoney(total, invoice.total_usd_cents, invoice.total_bs_cents);
    total.classList.toggle("line-through", invoice.status === "void");
    total.classList.toggle("text-ink-soft", invoice.status === "void");
  }
  const owes = slot(element, "[data-debe]");
  owes?.classList.toggle("hidden", invoice.status !== "pending");
  if (owes) setMoney(owes, invoice.balance_usd_cents);
}

function fill<T extends HTMLElement>(element: T, invoice: InvoiceSummaryBody): T {
  const created = new Date(invoice.created_at);
  element.dataset.id = invoice.id;
  const link = element.querySelector<HTMLAnchorElement>("[data-numero]");
  if (link) {
    link.href = invoiceUrl(invoice.id);
    link.textContent = `#${invoice.number}`;
    link.setAttribute("aria-label", `Ver factura #${invoice.number}`);
  }
  setText(element, "[data-fecha]", formatDate(created));
  setText(element, "[data-hora]", formatTime(created));
  setText(element, "[data-cliente]", invoice.customer?.name ?? "Consumidor final");
  setText(element, "[data-documento]", invoice.customer?.document ?? "");
  setText(element, "[data-pago]", PAYMENT_TYPE_LABELS[invoice.payment_type]);
  const meta = [formatDate(created), invoice.customer?.document ?? "", PAYMENT_TYPE_LABELS[invoice.payment_type]];
  setText(element, "[data-meta]", meta.filter((part) => part !== "").join(" · "));
  const badge = slot(element, "[data-estado]");
  if (badge) fillStatusBadge(badge, invoice.status);
  fillAmounts(element, invoice);
  return element;
}

/** Fila de la tabla de escritorio. */
export function invoiceRow(template: HTMLTemplateElement, invoice: InvoiceSummaryBody): HTMLTableRowElement {
  return fill(cloneTemplate(template, HTMLTableRowElement), invoice);
}

/** Tarjeta compacta del móvil. */
export function invoiceCard(template: HTMLTemplateElement, invoice: InvoiceSummaryBody): HTMLLIElement {
  return fill(cloneTemplate(template, HTMLLIElement), invoice);
}
