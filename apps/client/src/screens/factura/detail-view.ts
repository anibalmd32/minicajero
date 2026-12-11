import type { InvoiceDetailBody } from "../../api/invoices";
import { canPrint } from "../../platform/print";
import { formatDateTime } from "../../ui/date-format";
import { fillStatusBadge, PAYMENT_TYPE_LABELS } from "../../ui/invoice-labels";
import { customerStatementUrl, invoicePrintUrl } from "../../ui/links";
import { formatRate } from "../../ui/money";
import { customerFullName } from "../clientes/customer-format";
import { renderCredit, renderLines } from "./detail-lines";
import { canPay, voidNoticeText } from "./detail-text";
import type { DetailElements } from "./elements";

function renderHeader(elements: DetailElements, invoice: InvoiceDetailBody): void {
  const label = `Factura #${invoice.number}`;
  elements.title.textContent = label;
  elements.crumb.textContent = label;
  document.title = `${label} · MiniCajero`;
  const badge = elements.page.querySelector<HTMLElement>("[data-estado]");
  if (badge) fillStatusBadge(badge, invoice.status);
  elements.date.textContent = formatDateTime(new Date(invoice.created_at));
  elements.printLink.href = invoicePrintUrl(invoice.id);
  elements.printLink.classList.toggle("hidden", !canPrint());
  elements.payButton.classList.toggle("hidden", !canPay(invoice));
  elements.voidButton.classList.toggle("hidden", invoice.status === "void");
  elements.voidNotice.classList.toggle("hidden", invoice.status !== "void");
  elements.voidNotice.textContent = invoice.status === "void" ? voidNoticeText(invoice) : "";
}

function renderInfo(elements: DetailElements, invoice: InvoiceDetailBody): void {
  const customer = invoice.customer;
  elements.customer.textContent = customer
    ? `${customerFullName(customer)} (${customer.document})`
    : "Consumidor final";
  elements.customerLinks.classList.toggle("hidden", customer === null);
  if (customer) {
    elements.statementLink.href = customerStatementUrl(customer.id);
    elements.customerInvoices.href = `/facturas?cliente=${encodeURIComponent(customer.id)}`;
  }
  elements.paymentType.textContent = PAYMENT_TYPE_LABELS[invoice.payment_type];
  elements.rate.textContent = `Bs ${formatRate(invoice.rate)} por $`;
  elements.notesBlock.classList.toggle("hidden", !invoice.notes);
  elements.notes.textContent = invoice.notes ?? "";
}

/** Pinta la factura completa. */
export function renderInvoice(elements: DetailElements, invoice: InvoiceDetailBody): void {
  renderHeader(elements, invoice);
  renderInfo(elements, invoice);
  renderLines(elements, invoice);
  renderCredit(elements, invoice);
}
