import { EVENT_TYPES, onEvent, onResync } from "../../realtime/bus";

const MAX_ROWS = 12;

function prepend(list: HTMLElement, text: string): void {
  const item = document.createElement("li");
  item.className = "tabular-nums";
  item.textContent = text;
  list.prepend(item);
  while (list.children.length > MAX_ROWS) list.lastElementChild?.remove();
  list.closest("[data-eventos]")?.querySelector("[data-eventos-vacio]")?.classList.add("hidden");
}

/** Lista los eventos en vivo que recibe esta pestaña, del más nuevo al más viejo. */
export function bindEventLog(list: HTMLElement): void {
  for (const type of EVENT_TYPES) onEvent(type, (_payload, meta) => prepend(list, `#${meta.seq} · ${type}`));
  onResync(() => prepend(list, "Recargar datos (resync)"));
}
