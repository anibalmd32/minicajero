import { type ProductBody, productMovements, type StockMovementBody } from "../../api/products";
import { formatDateTime } from "../../ui/date-format";
import { cloneTemplate, setText } from "../../ui/dom";
import { createList } from "../../ui/list";
import { openModal } from "../../ui/modal";
import { unitsLabel } from "../../ui/number-input";
import { productLabel } from "../../ui/product-label";
import { describeReason, signedQuantity } from "../../ui/stock-reasons";
import type { InventoryElements } from "./elements";

const PAGE_SIZE = 20;

/** Modal con el historial de stock de un producto. */
export type StockHistory = { open: (product: ProductBody) => void; notifyMoved: (productId: string) => void };

function movementRow(template: HTMLTemplateElement, movement: StockMovementBody): HTMLLIElement {
  const row = cloneTemplate(template, HTMLLIElement);
  setText(row, "[data-motivo]", describeReason(movement));
  const when = formatDateTime(new Date(movement.created_at));
  setText(row, "[data-meta]", movement.device_name ? `${when} · ${movement.device_name}` : when);
  setText(row, "[data-cantidad]", signedQuantity(movement.delta));
  row.querySelector("[data-cantidad]")?.classList.add(movement.delta > 0 ? "text-success" : "text-error");
  setText(row, "[data-despues]", `Queda en ${unitsLabel(movement.stock_after)}`);
  return row;
}

/** Conecta el modal de historial. Se actualiza solo si llega un movimiento del producto abierto. */
export function bindStockHistory(elements: InventoryElements): StockHistory {
  let productId: string | null = null;
  const body = elements.historyList.querySelector<HTMLElement>("[data-filas]");
  const list = createList<StockMovementBody>({
    root: elements.historyList,
    noun: { one: "movimiento", other: "movimientos" },
    load: (offset) => productMovements(productId ?? "", PAGE_SIZE, offset),
    render: (items) => body?.replaceChildren(...items.map((m) => movementRow(elements.historyTemplate, m))),
  });
  elements.historyDialog.addEventListener("close", () => (productId = null));
  const open = (product: ProductBody) => {
    productId = product.id;
    setText(elements.historyDialog, "[data-producto]", productLabel(product));
    body?.replaceChildren();
    void list.goTo(0);
    openModal(elements.historyDialog);
  };
  const notifyMoved = (id: string) => {
    if (id === productId) void list.reload();
  };
  return { open, notifyMoved };
}
