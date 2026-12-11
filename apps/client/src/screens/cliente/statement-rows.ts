import type { PendingInvoiceBody, StatementEntry } from "../../api/payments";
import { formatDate, formatDateTime } from "../../ui/date-format";
import { cloneTemplate, setText } from "../../ui/dom";
import { invoiceUrl } from "../../ui/links";
import { setMoney } from "../../ui/money-slot";
import { canRevert, entryDetail } from "./statement-text";

function slot(row: HTMLElement, selector: string): HTMLElement {
  return row.querySelector<HTMLElement>(selector) ?? row;
}

function link(row: HTMLElement, id: string, number: number): void {
  const anchor = row.querySelector<HTMLAnchorElement>("[data-factura]");
  if (!anchor) return;
  anchor.href = invoiceUrl(id);
  anchor.textContent = `Factura #${number}`;
}

/** Fila de una factura pendiente, con su botón «Abonar». */
export function pendingRow(template: HTMLTemplateElement, invoice: PendingInvoiceBody): HTMLTableRowElement {
  const row = cloneTemplate(template, HTMLTableRowElement);
  row.dataset.id = invoice.id;
  link(row, invoice.id, invoice.number);
  setText(row, "[data-fecha]", formatDate(new Date(invoice.created_at)));
  setMoney(slot(row, "[data-total]"), invoice.total_usd_cents, invoice.total_bs_cents);
  setMoney(slot(row, "[data-abonado]"), invoice.payments_usd_cents, invoice.payments_bs_cents);
  setMoney(slot(row, "[data-saldo]"), invoice.balance_usd_cents);
  const button = row.querySelector<HTMLButtonElement>('[data-accion="abonar"]');
  button?.setAttribute("aria-label", `Abonar a la factura #${invoice.number}`);
  return row;
}

function hideEmptyMoney(cell: HTMLElement, usdCents: number, bsCents: number): void {
  cell.querySelector("[data-money]")?.classList.toggle("invisible", usdCents <= 0);
  setMoney(cell, usdCents, bsCents);
}

function fillAmounts(row: HTMLElement, entry: StatementEntry): void {
  hideEmptyMoney(slot(row, "[data-cargo]"), entry.charge_usd_cents, entry.charge_bs_cents);
  hideEmptyMoney(slot(row, "[data-abono]"), entry.credit_usd_cents, entry.credit_bs_cents);
  const isCredit = entry.credit_usd_cents > 0;
  const compact = slot(row, "[data-importe]");
  compact.classList.toggle("text-success", isCredit);
  setMoney(
    compact,
    isCredit ? entry.credit_usd_cents : entry.charge_usd_cents,
    isCredit ? entry.credit_bs_cents : entry.charge_bs_cents,
  );
  setMoney(slot(row, "[data-saldo]"), entry.balance_usd_cents);
}

/** Fila de un movimiento (factura o abono) con el saldo acumulado. */
export function entryRow(template: HTMLTemplateElement, entry: StatementEntry): HTMLTableRowElement {
  const row = cloneTemplate(template, HTMLTableRowElement);
  const date = formatDateTime(new Date(entry.date));
  row.classList.toggle("opacity-60", !entry.counts);
  setText(row, "[data-fecha]", date);
  setText(row, "[data-fecha-corta]", date);
  setText(row, "[data-prefijo]", entry.kind === "payment" ? "Abono a" : "");
  link(row, entry.invoice_id, entry.invoice_number);
  slot(row, "[data-anulada]").classList.toggle("hidden", entry.invoice_status !== "void");
  setText(row, "[data-detalle]", entryDetail(entry));
  setText(row, "[data-nota]", entry.notes ?? "");
  const revert = row.querySelector<HTMLButtonElement>('[data-accion="revertir"]');
  if (revert && canRevert(entry)) {
    revert.classList.remove("hidden");
    revert.dataset.id = entry.payment_id ?? "";
    row.dataset.revertir = entry.payment_id ?? "";
    row.classList.add("cursor-pointer");
  }
  fillAmounts(row, entry);
  return row;
}
