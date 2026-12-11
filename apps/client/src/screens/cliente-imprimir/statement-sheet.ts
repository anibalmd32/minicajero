import type { CustomerStatement, StatementEntry } from "../../api/payments";
import { formatDate, formatDateTime, formatFullDate, formatTime } from "../../ui/date-format";
import { cloneTemplate, setText } from "../../ui/dom";
import { formatRate } from "../../ui/money";
import { currentRate } from "../../ui/money-preferences";
import { sheetAmount } from "../../ui/print/sheet-money";
import { currencyLabel } from "../cliente/statement-text";
import { customerFullName, formatPhone } from "../clientes/customer-format";

/** Concepto de un movimiento en la hoja, como 1.x. */
export function entryConcept(entry: StatementEntry): string {
  if (entry.kind === "payment") {
    return `Abono a factura #${entry.invoice_number} (en ${currencyLabel(entry.currency)}, tasa Bs ${formatRate(entry.rate)})`;
  }
  const label = `Factura #${entry.invoice_number}`;
  if (entry.invoice_status === "void") return `${label} · anulada, no suma al saldo`;
  return `${label} · ${entry.payment_type === "cash" ? "contado" : "fiado"}`;
}

function amountOrDash(usdCents: number, bsCents: number): string {
  return usdCents > 0 ? sheetAmount(usdCents, bsCents) : "—";
}

function inlineLine(entry: StatementEntry): string {
  const parts = [formatDate(new Date(entry.date))];
  if (entry.charge_usd_cents > 0) parts.push(`Cargo ${sheetAmount(entry.charge_usd_cents, entry.charge_bs_cents)}`);
  if (entry.credit_usd_cents > 0) parts.push(`Abono ${sheetAmount(entry.credit_usd_cents, entry.credit_bs_cents)}`);
  return parts.join(" · ");
}

function entryRow(template: HTMLTemplateElement, entry: StatementEntry): HTMLTableRowElement {
  const row = cloneTemplate(template, HTMLTableRowElement);
  row.classList.toggle("sheet-row-void", !entry.counts);
  setText(row, '[data-celda="fecha"]', formatDateTime(new Date(entry.date)));
  setText(row, '[data-celda="concepto"]', entryConcept(entry));
  setText(row, '[data-celda="nota"]', entry.notes ?? "");
  setText(row, '[data-celda="linea"]', inlineLine(entry));
  setText(row, '[data-celda="cargo"]', amountOrDash(entry.charge_usd_cents, entry.charge_bs_cents));
  setText(row, '[data-celda="abono"]', amountOrDash(entry.credit_usd_cents, entry.credit_bs_cents));
  setText(row, '[data-celda="saldo"]', sheetAmount(entry.balance_usd_cents));
  return row;
}

function part(sheet: HTMLElement, name: string): HTMLElement {
  return sheet.querySelector<HTMLElement>(`[data-hoja="${name}"]`) ?? sheet;
}

/** Pinta la hoja del estado de cuenta. */
export function renderStatementSheet(
  sheet: HTMLElement,
  template: HTMLTemplateElement,
  statement: CustomerStatement,
): void {
  const { customer, summary } = statement;
  const generated = new Date(statement.generated_at);
  part(sheet, "fecha").textContent = formatFullDate(generated);
  part(sheet, "hora").textContent = formatTime(generated);
  part(sheet, "cliente").textContent = customerFullName(customer);
  part(sheet, "documento").textContent = `Documento: ${customer.document}`;
  const phone = formatPhone(customer.phone);
  part(sheet, "telefono").textContent = phone ? `Teléfono: ${phone}` : "";
  part(sheet, "telefono").classList.toggle("hidden", phone === "");
  const owes = summary.balance_usd_cents > 0;
  part(sheet, "saldo-cabecera").textContent = owes ? sheetAmount(summary.balance_usd_cents) : "Al día";
  part(sheet, "movimientos").replaceChildren(...statement.entries.map((entry) => entryRow(template, entry)));
  part(sheet, "vacio").classList.toggle("hidden", statement.entries.length > 0);
  const rate = currentRate();
  part(sheet, "tasa").textContent = rate === null ? "sin tasa" : `Bs ${formatRate(rate)} por $`;
  part(sheet, "fiado").textContent = sheetAmount(summary.credit_sales_usd_cents);
  part(sheet, "abonado").textContent = sheetAmount(summary.payments_usd_cents, summary.payments_bs_cents);
  part(sheet, "saldo").textContent = sheetAmount(summary.balance_usd_cents);
}
