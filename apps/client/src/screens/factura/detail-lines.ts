import type { InvoiceDetailBody, InvoiceItemBody } from "../../api/invoices";
import type { PaymentBody } from "../../api/payments";
import { formatDateTime } from "../../ui/date-format";
import { cloneTemplate, setText } from "../../ui/dom";
import { setMoney } from "../../ui/money-slot";
import { formatInteger, unitsLabel } from "../../ui/number-input";
import { sheetAmount } from "../../ui/print/sheet-money";
import { paymentDetail, totalUnits } from "./detail-text";
import type { DetailElements } from "./elements";

const TWO_COLUMNS = "lg:grid-cols-[minmax(0,1fr)_22rem]";
const percentFormat = new Intl.NumberFormat("es-VE", { maximumFractionDigits: 2 });

function money(root: ParentNode, selector: string, usd: number, bs?: number): void {
  const slot = root.querySelector<HTMLElement>(selector);
  if (slot) setMoney(slot, usd, bs);
}

function lineRow(template: HTMLTemplateElement, item: InvoiceItemBody): HTMLTableRowElement {
  const row = cloneTemplate(template, HTMLTableRowElement);
  setText(row, "[data-nombre]", item.product_name);
  setText(row, "[data-codigo]", item.product_code ?? "");
  setText(row, "[data-cantidad]", formatInteger(item.quantity));
  setText(row, "[data-unitario-corto]", `${sheetAmount(item.unit_price_usd_cents, item.unit_price_bs_cents)} c/u`);
  money(row, "[data-unitario]", item.unit_price_usd_cents, item.unit_price_bs_cents);
  money(row, "[data-importe]", item.line_total_usd_cents, item.line_total_bs_cents);
  return row;
}

/** Líneas y totales con el snapshot de la venta. */
export function renderLines(elements: DetailElements, invoice: InvoiceDetailBody): void {
  elements.lines.replaceChildren(...invoice.items.map((item) => lineRow(elements.lineTemplate, item)));
  elements.units.textContent = `· ${unitsLabel(totalUnits(invoice))}`;
  const section = elements.lines.closest("section") ?? elements.page;
  money(section, '[data-total="subtotal"]', invoice.subtotal_usd_cents, invoice.subtotal_bs_cents);
  money(section, '[data-total="iva"]', invoice.tax_usd_cents, invoice.tax_bs_cents);
  money(section, '[data-total="total"]', invoice.total_usd_cents, invoice.total_bs_cents);
  section.querySelector("[data-fila-iva]")?.classList.toggle("hidden", invoice.tax_percent === 0);
  setText(section, "[data-iva-texto]", `IVA (${percentFormat.format(invoice.tax_percent)} %)`);
  section.querySelector('[data-total="total"]')?.classList.toggle("line-through", invoice.status === "void");
}

function paymentRow(template: HTMLTemplateElement, payment: PaymentBody, revertible: boolean): HTMLLIElement {
  const row = cloneTemplate(template, HTMLLIElement);
  setText(row, "[data-fecha]", formatDateTime(new Date(payment.created_at)));
  setText(row, "[data-detalle]", paymentDetail(payment));
  setText(row, "[data-nota]", payment.notes ?? "");
  money(row, "[data-monto]", payment.amount_usd_cents, payment.amount_bs_cents);
  const revert = row.querySelector<HTMLButtonElement>('[data-accion="revertir"]');
  if (revert) {
    revert.dataset.id = payment.id;
    revert.classList.toggle("hidden", !revertible);
  }
  return row;
}

/** Lo abonado, el saldo (a la tasa vigente) y los abonos de una factura fiada. */
export function renderCredit(elements: DetailElements, invoice: InvoiceDetailBody): void {
  const credit = invoice.payment_type === "credit";
  elements.credit.classList.toggle("hidden", !credit);
  elements.credit.parentElement?.classList.toggle(TWO_COLUMNS, credit);
  money(elements.credit, '[data-credito="abonado"]', invoice.payments_usd_cents, invoice.payments_bs_cents);
  money(elements.credit, '[data-credito="saldo"]', invoice.balance_usd_cents);
  elements.credit
    .querySelector('[data-credito="saldo"]')
    ?.classList.toggle("text-error", invoice.balance_usd_cents > 0);
  elements.noPayments.classList.toggle("hidden", invoice.payments.length > 0);
  const revertible = invoice.status !== "void";
  elements.payments.replaceChildren(
    ...invoice.payments.map((p) => paymentRow(elements.paymentTemplate, p, revertible)),
  );
}
