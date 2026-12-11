import { errorMessage } from "../../api/api-error";
import { listStockMovements, type StockMovementBody } from "../../api/stock-movements";
import { businessDate } from "../../ui/business-day";
import { flash } from "../../ui/flash";
import { withBusyButton } from "../../ui/form/busy-button";
import { setListState } from "../../ui/list";
import { showToast } from "../../ui/toast";
import type { MovementElements } from "./elements";
import { arrivesOnTop, capMovements, mergeMovements } from "./movement-feed";
import { filtersQuery, type MovementFilters } from "./movement-filters";
import { movementRow } from "./movement-row";

const PAGE_SIZE = 50;

/** Lista de movimientos por cursor: primera página, «Cargar más» y entradas en vivo arriba. */
export type MovementList = {
  reload: () => Promise<void>;
  prepend: (movements: StockMovementBody[]) => void;
  has: (id: string) => boolean;
};

type State = {
  items: StockMovementBody[];
  cursor: string | null;
  request: number;
  loaded: boolean;
  arrivedWhileLoading: StockMovementBody[] | null;
};

function rowsFor(elements: MovementElements, movements: readonly StockMovementBody[]): HTMLLIElement[] {
  const today = businessDate(new Date());
  return movements.map((movement) => movementRow(elements.rowTemplate, movement, today));
}

function showFooter(elements: MovementElements, state: State): void {
  elements.moreButton.classList.toggle("hidden", state.cursor === null);
  setListState(elements.list, state.items.length === 0 ? "empty" : "ready");
}

function render(elements: MovementElements, state: State): void {
  elements.rows.replaceChildren(...rowsFor(elements, state.items));
  showFooter(elements, state);
}

/** Deja en memoria y en pantalla solo los más nuevos; lo que sale se vuelve a pedir con «Cargar más». */
function trim(elements: MovementElements, state: State): void {
  const capped = capMovements(state.items, state.cursor);
  state.items = capped.items;
  state.cursor = capped.cursor;
  while (elements.rows.childElementCount > state.items.length) elements.rows.lastElementChild?.remove();
}

function addOnTop(elements: MovementElements, state: State, movements: StockMovementBody[]): void {
  const fresh = movements.filter((movement) => !state.items.some((item) => item.id === movement.id));
  const onTop = arrivesOnTop(state.items, fresh);
  state.items = mergeMovements(state.items, fresh);
  if (onTop) elements.rows.prepend(...rowsFor(elements, mergeMovements([], fresh)));
  else elements.rows.replaceChildren(...rowsFor(elements, state.items));
  trim(elements, state);
  for (const movement of fresh) {
    const row = elements.rows.querySelector<HTMLElement>(`[data-id="${CSS.escape(movement.id)}"]`);
    if (row) flash(row);
  }
  showFooter(elements, state);
}

async function loadPage(elements: MovementElements, state: State, filters: MovementFilters, first: boolean) {
  const request = ++state.request;
  if (first) state.arrivedWhileLoading = [];
  const page = await listStockMovements(filtersQuery(filters), first ? null : state.cursor, PAGE_SIZE);
  if (request !== state.request) return;
  state.items = mergeMovements(first ? (state.arrivedWhileLoading ?? []) : state.items, page.items);
  state.arrivedWhileLoading = null;
  state.cursor = page.next_cursor;
  state.loaded = true;
  render(elements, state);
}

/**
 * Monta la lista. `filters` da los filtros vigentes en cada carga. Los movimientos que llegan en vivo durante una
 * carga se conservan: la respuesta puede ser anterior a ellos.
 */
export function createMovementList(elements: MovementElements, filters: () => MovementFilters): MovementList {
  const state: State = { items: [], cursor: null, request: 0, loaded: false, arrivedWhileLoading: null };
  const reload = async () => {
    if (!state.loaded) setListState(elements.list, "loading");
    try {
      await loadPage(elements, state, filters(), true);
    } catch (error) {
      state.arrivedWhileLoading = null;
      if (!state.loaded) setListState(elements.list, "error", errorMessage(error));
    }
  };
  elements.list.querySelector("[data-list-retry]")?.addEventListener("click", () => void reload());
  elements.moreButton.addEventListener("click", () => {
    void withBusyButton(elements.moreButton, () => loadPage(elements, state, filters(), false)).catch((error) =>
      showToast(errorMessage(error), "error"),
    );
  });
  const prepend = (movements: StockMovementBody[]) => {
    state.arrivedWhileLoading?.push(...movements);
    if (state.loaded) addOnTop(elements, state, movements);
  };
  return { reload, prepend, has: (id) => state.items.some((movement) => movement.id === id) };
}
