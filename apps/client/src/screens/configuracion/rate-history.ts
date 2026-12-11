import { getRateHistory, type RateHistoryItem } from "../../api/exchange-rate";
import { formatDateTime } from "../../ui/date-format";
import { cloneTemplate, setText } from "../../ui/dom";
import { createList, type ListController } from "../../ui/list";
import { formatRate } from "../../ui/money";
import { sourceLabel } from "./rate-view";

const PAGE_SIZE = 10;

function historyRow(template: HTMLTemplateElement, item: RateHistoryItem): HTMLTableRowElement {
  const row = cloneTemplate(template, HTMLTableRowElement);
  setText(row, "[data-registrada]", formatDateTime(new Date(item.created_at)));
  setText(row, "[data-tasa]", formatRate(item.rate));
  setText(row, "[data-origen]", sourceLabel(item.source));
  row.querySelector("[data-origen]")?.classList.add(item.source === "api" ? "badge-primary" : "badge-neutral");
  setText(row, "[data-oficial]", item.api_date ? formatDateTime(new Date(item.api_date)) : "—");
  return row;
}

/** Historial de tasas paginado de 10 en 10, como 1.x. */
export function mountRateHistory(root: HTMLElement, template: HTMLTemplateElement): ListController {
  const body = root.querySelector<HTMLElement>("[data-filas]");
  const list = createList<RateHistoryItem>({
    root,
    noun: { one: "tasa", other: "tasas" },
    load: (offset) => getRateHistory(PAGE_SIZE, offset),
    render: (items) => body?.replaceChildren(...items.map((item) => historyRow(template, item))),
  });
  void list.goTo(0);
  return list;
}
