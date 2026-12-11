import type { StockMovementBody } from "../../api/stock-movements";
import { onEvent, onResync } from "../../realtime/bus";
import type { MovementElements } from "./elements";
import { mergeMovements, movementFromEvent, newMovementsLabel } from "./movement-feed";
import { type MovementFilters, matchesFilters } from "./movement-filters";
import type { MovementList } from "./movement-list";

const NEAR_TOP_PX = 80;

/** Movimientos en vivo: arriba al momento si se ve el principio de la lista; si no, esperan tras un botón. */
export type MovementLive = { clearPending: () => void };

function nearTop(elements: MovementElements): boolean {
  return elements.list.getBoundingClientRect().top >= -NEAR_TOP_PX;
}

function pendingQueue(elements: MovementElements, list: MovementList) {
  let pending: StockMovementBody[] = [];
  const showButton = () => {
    elements.newButton.textContent = newMovementsLabel(pending.length);
    elements.newButton.classList.toggle("hidden", pending.length === 0);
  };
  const flush = () => {
    if (pending.length === 0) return;
    list.prepend(pending);
    pending = [];
    showButton();
  };
  const add = (movement: StockMovementBody) => {
    pending = mergeMovements(pending, [movement]);
    if (nearTop(elements)) flush();
    else showButton();
  };
  const clear = () => {
    pending = [];
    showButton();
  };
  return { add, flush, clear };
}

/** Conecta `stock.moved` y `resync` con la lista sin mover la posición de quien bajó en ella. */
export function bindMovementLive(
  elements: MovementElements,
  list: MovementList,
  filters: () => MovementFilters,
): MovementLive {
  const queue = pendingQueue(elements, list);
  onEvent("stock.moved", (moved, meta) => {
    const movement = movementFromEvent(moved, meta.createdAt);
    if (matchesFilters(movement, filters()) && !list.has(movement.id)) queue.add(movement);
  });
  elements.newButton.addEventListener("click", () => {
    queue.flush();
    elements.list.scrollIntoView({ block: "start" });
    elements.rows.querySelector<HTMLElement>("a")?.focus({ preventScroll: true });
  });
  window.addEventListener("scroll", () => nearTop(elements) && queue.flush(), { passive: true });
  onResync(() => {
    queue.clear();
    void list.reload();
  });
  return { clearPending: queue.clear };
}
