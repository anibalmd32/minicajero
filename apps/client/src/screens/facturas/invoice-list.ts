import { type InvoicePage, type InvoiceSummaryBody, listInvoices } from "../../api/invoices";
import { replaceKeyed, setText } from "../../ui/dom";
import { flash } from "../../ui/flash";
import { createList, type ListController } from "../../ui/list";
import { setMoney } from "../../ui/money-slot";
import { formatInteger } from "../../ui/number-input";
import type { InvoiceElements } from "./elements";
import { filtersToQuery, type InvoiceFilters, invoiceEmptyState } from "./invoice-filters";
import type { RowPatch } from "./invoice-live";
import { invoiceCard, invoiceRow } from "./invoice-row";

const PAGE_SIZE = 20;

/** Listado de facturas con su página visible, para corregir filas en vivo. */
export type InvoiceList = ListController & { visibleIds: () => ReadonlySet<string>; patch: (change: RowPatch) => void };

function renderTotals(elements: InvoiceElements, page: InvoicePage): void {
  const totals = page.totals;
  const voided =
    totals.voided > 0 ? ` (${formatInteger(totals.voided)} ${totals.voided === 1 ? "anulada" : "anuladas"})` : "";
  setText(elements.list, '[data-totales="cuenta"]', `${formatInteger(totals.invoices)}${voided}`);
  const sold = elements.list.querySelector<HTMLElement>('[data-totales="vendido"]');
  if (sold) setMoney(sold, totals.total_usd_cents, totals.total_bs_cents);
  const due = elements.list.querySelector<HTMLElement>('[data-totales="por-cobrar"]');
  if (due) setMoney(due, totals.balance_usd_cents);
}

function renderEmpty(elements: InvoiceElements, filters: InvoiceFilters): void {
  const empty = invoiceEmptyState(filters);
  setText(elements.list, "[data-empty-title]", empty.title);
  setText(elements.list, "[data-empty-text]", empty.text);
  elements.emptyAction.textContent = empty.clears ? "Quitar filtros" : "Ir a Ventas";
  elements.emptyAction.dataset.quitaFiltros = String(empty.clears);
}

function patchRow(elements: InvoiceElements, items: Map<string, InvoiceSummaryBody>, change: RowPatch): void {
  const invoice = items.get(change.id);
  if (!invoice || (invoice.status === change.status && invoice.balance_usd_cents === change.balanceUsdCents)) return;
  const next = { ...invoice, status: change.status, balance_usd_cents: change.balanceUsdCents };
  items.set(change.id, next);
  replaceKeyed(elements.rows, change.id, invoiceRow(elements.rowTemplate, next));
  replaceKeyed(elements.cards, change.id, invoiceCard(elements.cardTemplate, next));
  for (const element of document.querySelectorAll(`[data-id="${CSS.escape(change.id)}"]`)) flash(element);
}

/** Monta el listado. `filters` da los filtros vigentes en cada carga. */
export function createInvoiceList(elements: InvoiceElements, filters: () => InvoiceFilters): InvoiceList {
  const items = new Map<string, InvoiceSummaryBody>();
  const render = (invoices: InvoiceSummaryBody[]) => {
    items.clear();
    for (const invoice of invoices) items.set(invoice.id, invoice);
    elements.rows.replaceChildren(...invoices.map((invoice) => invoiceRow(elements.rowTemplate, invoice)));
    elements.cards.replaceChildren(...invoices.map((invoice) => invoiceCard(elements.cardTemplate, invoice)));
  };
  const load = async (offset: number) => {
    const current = filters();
    renderEmpty(elements, current);
    const page = await listInvoices(filtersToQuery(current), PAGE_SIZE, offset);
    renderTotals(elements, page);
    return page;
  };
  const list = createList<InvoiceSummaryBody>({
    root: elements.list,
    noun: { one: "factura", other: "facturas" },
    load,
    render,
  });
  const patch = (change: RowPatch) => patchRow(elements, items, change);
  return { ...list, visibleIds: () => new Set(items.keys()), patch };
}
