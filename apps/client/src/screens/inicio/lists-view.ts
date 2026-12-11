import type { Dashboard, DashboardDebtor } from "../../api/dashboard";
import type { StockMovementBody } from "../../api/stock-movements";
import { businessDate } from "../../ui/business-day";
import { formatDate } from "../../ui/date-format";
import { cloneTemplate, setText } from "../../ui/dom";
import { customerStatementUrl } from "../../ui/links";
import { setMoney } from "../../ui/money-slot";
import { movementRow } from "../movimientos/movement-row";
import { plural } from "./dashboard-text";
import type { DashboardElements } from "./elements";

function debtorRow(template: HTMLTemplateElement, debtor: DashboardDebtor): HTMLLIElement {
  const row = cloneTemplate(template, HTMLLIElement);
  const link = row.querySelector<HTMLAnchorElement>("[data-enlace]");
  if (link) link.href = customerStatementUrl(debtor.id);
  setText(row, "[data-nombre]", debtor.name);
  const since = formatDate(new Date(debtor.oldest_pending_at));
  setText(
    row,
    "[data-meta]",
    `${debtor.document} · ${plural(debtor.pending_invoices, "factura", "facturas")} desde el ${since}`,
  );
  const balance = row.querySelector<HTMLElement>("[data-saldo]");
  if (balance) setMoney(balance, debtor.balance_usd_cents);
  return row;
}

/** Clientes que más deben. */
export function renderDebtors(elements: DashboardElements, data: Dashboard): void {
  elements.debtors.replaceChildren(...data.top_debtors.map((debtor) => debtorRow(elements.debtorTemplate, debtor)));
  elements.debtorsEmpty.classList.toggle("hidden", data.top_debtors.length > 0);
}

/** Últimos movimientos de stock, con la misma fila que Movimientos. */
export function renderMovements(elements: DashboardElements, movements: StockMovementBody[]): void {
  const today = businessDate(new Date());
  elements.movements.replaceChildren(...movements.map((m) => movementRow(elements.movementTemplate, m, today)));
  elements.movementsEmpty.classList.toggle("hidden", movements.length > 0);
}
