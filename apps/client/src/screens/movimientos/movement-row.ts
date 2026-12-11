import type { StockMovementBody } from "../../api/stock-movements";
import { businessDate } from "../../ui/business-day";
import { formatDateTime, formatTime } from "../../ui/date-format";
import { cloneTemplate, setText } from "../../ui/dom";
import { invoiceUrl, productUrl } from "../../ui/links";
import { unitsLabel } from "../../ui/number-input";
import { describeReason, signedQuantity } from "../../ui/stock-reasons";

function fillReason(row: HTMLElement, movement: StockMovementBody): void {
  const invoice = row.querySelector<HTMLAnchorElement>("[data-factura]");
  const linked = movement.invoice_id !== null && movement.invoice_number !== null && invoice !== null;
  if (linked && invoice && movement.invoice_id) {
    invoice.href = invoiceUrl(movement.invoice_id);
    invoice.textContent = describeReason(movement);
    invoice.classList.remove("hidden");
  } else {
    setText(row, "[data-motivo]", describeReason(movement));
  }
  setText(row, "[data-dispositivo]", movement.device_name ? ` · ${movement.device_name}` : "");
}

/** Fila de un movimiento: hora, producto, motivo, dispositivo, cantidad con signo y stock que quedó. */
export function movementRow(template: HTMLTemplateElement, movement: StockMovementBody, today: string): HTMLLIElement {
  const row = cloneTemplate(template, HTMLLIElement);
  const created = new Date(movement.created_at);
  row.dataset.id = movement.id;
  const time = row.querySelector<HTMLTimeElement>("[data-hora]");
  if (time) {
    time.dateTime = movement.created_at;
    time.textContent = businessDate(created) === today ? formatTime(created) : formatDateTime(created);
  }
  const product = row.querySelector<HTMLAnchorElement>("[data-producto]");
  if (product) {
    product.href = productUrl(movement.product_id);
    product.textContent = movement.product_name;
  }
  fillReason(row, movement);
  setText(row, "[data-cantidad]", signedQuantity(movement.delta));
  row.querySelector("[data-cantidad]")?.classList.add(movement.delta > 0 ? "text-success" : "text-error");
  setText(row, "[data-despues]", `Queda en ${unitsLabel(movement.stock_after)}`);
  return row;
}
