import type { CustomerStatement } from "../../api/payments";
import { platform } from "../../platform/runtime";
import { formatDate } from "../../ui/date-format";
import { customerPrintUrl } from "../../ui/links";
import { setMoney } from "../../ui/money-slot";
import { customerFullName, formatPhone } from "../clientes/customer-format";
import type { StatementElements } from "./elements";
import { entryRow, pendingRow } from "./statement-rows";
import { entriesCountText, pendingCountText } from "./statement-text";

function summarySlot(elements: StatementElements, name: string): HTMLElement {
  return elements.page.querySelector<HTMLElement>(`[data-resumen="${name}"]`) ?? elements.page;
}

function renderHeader(elements: StatementElements, statement: CustomerStatement): void {
  const { customer, summary } = statement;
  const name = customerFullName(customer);
  elements.name.textContent = name;
  const phone = formatPhone(customer.phone);
  elements.meta.textContent = [customer.document, phone].filter((part) => part !== "").join(" · ");
  document.title = `${name} · Estado de cuenta · MiniCajero`;
  elements.invoicesLink.href = `/facturas?cliente=${encodeURIComponent(customer.id)}`;
  elements.printLink.href = customerPrintUrl(customer.id);
  elements.printLink.classList.toggle("hidden", platform() === "android");
  elements.payButton.classList.toggle("hidden", summary.balance_usd_cents <= 0);
}

function renderSummary(elements: StatementElements, statement: CustomerStatement): void {
  const { summary } = statement;
  const owes = summary.balance_usd_cents > 0;
  const balance = summarySlot(elements, "saldo");
  balance.classList.toggle("text-error", owes);
  setMoney(balance, summary.balance_usd_cents);
  summarySlot(elements, "al-dia").classList.toggle("hidden", owes);
  summarySlot(elements, "pendientes").textContent = pendingCountText(summary, (iso) => formatDate(new Date(iso)));
  setMoney(summarySlot(elements, "fiado"), summary.credit_sales_usd_cents);
  setMoney(summarySlot(elements, "abonado"), summary.payments_usd_cents, summary.payments_bs_cents);
  setMoney(summarySlot(elements, "contado"), summary.cash_sales_usd_cents);
}

/** Pinta el estado de cuenta completo: cabecera, resumen, pendientes y movimientos. */
export function renderStatement(elements: StatementElements, statement: CustomerStatement): void {
  renderHeader(elements, statement);
  renderSummary(elements, statement);
  const pending = statement.pending_invoices;
  elements.pendingSection.classList.toggle("hidden", pending.length === 0);
  elements.pendingRows.replaceChildren(...pending.map((invoice) => pendingRow(elements.pendingTemplate, invoice)));
  const entries = statement.entries;
  elements.entriesCount.textContent = entriesCountText(entries.length);
  elements.entriesEmpty.classList.toggle("hidden", entries.length > 0);
  elements.entriesTable.classList.toggle("hidden", entries.length === 0);
  elements.entryRows.replaceChildren(...entries.map((entry) => entryRow(elements.entryTemplate, entry)));
}
