import type { InvoiceDetailBody, InvoiceItemBody } from "../../api/invoices";
import { formatFullDate, formatTime } from "../../ui/date-format";
import { cloneTemplate, setText } from "../../ui/dom";
import { PAYMENT_TYPE_LABELS } from "../../ui/invoice-labels";
import { formatRate } from "../../ui/money";
import { usdToBsCents } from "../../ui/money-convert";
import { formatBs, formatUsd } from "../../ui/money-format";
import { currentRate } from "../../ui/money-preferences";
import { formatInteger } from "../../ui/number-input";
import { sheetAmount } from "../../ui/print/sheet-money";
import { customerFullName, formatPhone } from "../clientes/customer-format";
import { voidNoticeText } from "../factura/detail-text";

const percentFormat = new Intl.NumberFormat("es-VE", { maximumFractionDigits: 2 });

function part(sheet: HTMLElement, name: string): HTMLElement {
  return sheet.querySelector<HTMLElement>(`[data-hoja="${name}"]`) ?? sheet;
}

function optional(sheet: HTMLElement, name: string, text: string): void {
  part(sheet, name).textContent = text;
  part(sheet, name).classList.toggle("hidden", text === "");
}

function lineRow(template: HTMLTemplateElement, item: InvoiceItemBody): HTMLTableRowElement {
  const row = cloneTemplate(template, HTMLTableRowElement);
  const unit = sheetAmount(item.unit_price_usd_cents, item.unit_price_bs_cents);
  setText(row, '[data-celda="cantidad"]', formatInteger(item.quantity));
  setText(row, '[data-celda="nombre"]', item.product_name);
  setText(row, '[data-celda="codigo"]', item.product_code ? `Cód. ${item.product_code}` : "");
  setText(row, '[data-celda="linea"]', `${formatInteger(item.quantity)} × ${unit}`);
  setText(row, '[data-celda="unitario"]', unit);
  setText(row, '[data-celda="importe"]', sheetAmount(item.line_total_usd_cents, item.line_total_bs_cents));
  return row;
}

function renderParties(sheet: HTMLElement, invoice: InvoiceDetailBody): void {
  const customer = invoice.customer;
  part(sheet, "cliente").textContent = customer ? customerFullName(customer) : "Consumidor final";
  optional(sheet, "documento", customer ? `Documento: ${customer.document}` : "");
  const phone = formatPhone(customer?.phone ?? null);
  optional(sheet, "telefono", phone ? `Teléfono: ${phone}` : "");
  part(sheet, "condicion").textContent = PAYMENT_TYPE_LABELS[invoice.payment_type];
}

function balanceToday(usdCents: number): string {
  const rate = currentRate();
  const bs = rate === null ? "" : ` (${formatBs(usdToBsCents(usdCents, rate))} a la tasa de hoy)`;
  return `${formatUsd(usdCents)}${bs}`;
}

function renderTotals(sheet: HTMLElement, invoice: InvoiceDetailBody): void {
  part(sheet, "tasa").textContent = `Bs ${formatRate(invoice.rate)} por $`;
  optional(sheet, "notas", invoice.notes ?? "");
  part(sheet, "subtotal").textContent = sheetAmount(invoice.subtotal_usd_cents, invoice.subtotal_bs_cents);
  part(sheet, "iva-texto").textContent = `IVA (${percentFormat.format(invoice.tax_percent)} %)`;
  part(sheet, "iva").textContent = sheetAmount(invoice.tax_usd_cents, invoice.tax_bs_cents);
  part(sheet, "total-usd").textContent = formatUsd(invoice.total_usd_cents);
  part(sheet, "total-bs").textContent = formatBs(invoice.total_bs_cents);
  const credit = invoice.payment_type === "credit" && invoice.status !== "void";
  part(sheet, "credito").classList.toggle("hidden", !credit);
  part(sheet, "nota-saldo").classList.toggle("hidden", !credit || invoice.balance_usd_cents <= 0);
  part(sheet, "abonado").textContent = sheetAmount(invoice.payments_usd_cents, invoice.payments_bs_cents);
  part(sheet, "saldo").textContent = invoice.balance_usd_cents > 0 ? balanceToday(invoice.balance_usd_cents) : "Pagada";
}

/** Pinta la hoja de la factura con el snapshot de la venta, como 1.x. */
export function renderInvoiceSheet(
  sheet: HTMLElement,
  template: HTMLTemplateElement,
  invoice: InvoiceDetailBody,
): void {
  const created = new Date(invoice.created_at);
  const isVoid = invoice.status === "void";
  sheet.classList.toggle("is-void", isVoid);
  part(sheet, "marca").classList.toggle("hidden", !isVoid);
  optional(sheet, "anulada", isVoid ? voidNoticeText(invoice) : "");
  part(sheet, "numero").textContent = `#${invoice.number}`;
  part(sheet, "fecha").textContent = formatFullDate(created);
  part(sheet, "hora").textContent = formatTime(created);
  renderParties(sheet, invoice);
  part(sheet, "lineas").replaceChildren(...invoice.items.map((item) => lineRow(template, item)));
  renderTotals(sheet, invoice);
}
