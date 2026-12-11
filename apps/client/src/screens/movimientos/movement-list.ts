import { errorMessage } from "../../api/api-error";
import { listStockMovements, type StockMovementBody } from "../../api/stock-movements";
import { businessDate } from "../../ui/business-day";
import { flash } from "../../ui/flash";
import { withBusyButton } from "../../ui/form/busy-button";
import { setListState } from "../../ui/list";
import type { MovementElements } from "./elements";
import { mergeMovements } from "./movement-feed";
import { filtersQuery, type MovementFilters } from "./movement-filters";
import { movementRow } from "./movement-row";

const PAGE_SIZE = 50;

/** Lista de movimientos por cursor: primera página, «Cargar más» y entradas en vivo arriba. */
export type MovementList = {
  reload: () => Promise<void>;
  prepend: (movements: StockMovementBody[]) => void;
  has: (id: string) => boolean;
};

type State = { items: StockMovementBody[]; cursor: string | null; request: number };

function render(elements: MovementElements, state: State, fresh: ReadonlySet<string> = new Set()): void {
  const today = businessDate(new Date());
  const rows = state.items.map((movement) => movementRow(elements.rowTemplate, movement, today));
  elements.rows.replaceChildren(...rows);
  for (const row of rows) if (fresh.has(row.dataset.id ?? "")) flash(row);
  elements.moreButton.classList.toggle("hidden", state.cursor === null);
  setListState(elements.list, state.items.length === 0 ? "empty" : "ready");
}

async function loadPage(elements: MovementElements, state: State, filters: MovementFilters, first: boolean) {
  const request = ++state.request;
  const page = await listStockMovements(filtersQuery(filters), first ? null : state.cursor, PAGE_SIZE);
  if (request !== state.request) return;
  state.items = first ? page.items : mergeMovements(state.items, page.items);
  state.cursor = page.next_cursor;
  render(elements, state);
}

/** Monta la lista. `filters` da los filtros vigentes en cada carga. */
export function createMovementList(elements: MovementElements, filters: () => MovementFilters): MovementList {
  const state: State = { items: [], cursor: null, request: 0 };
  const reload = async () => {
    if (state.items.length === 0) setListState(elements.list, "loading");
    try {
      await loadPage(elements, state, filters(), true);
    } catch (error) {
      setListState(elements.list, "error", errorMessage(error));
    }
  };
  elements.list.querySelector("[data-list-retry]")?.addEventListener("click", () => void reload());
  elements.moreButton.addEventListener("click", () => {
    void withBusyButton(elements.moreButton, () => loadPage(elements, state, filters(), false)).catch((error) =>
      setListState(elements.list, "error", errorMessage(error)),
    );
  });
  const prepend = (movements: StockMovementBody[]) => {
    state.items = mergeMovements(state.items, movements);
    render(elements, state, new Set(movements.map((movement) => movement.id)));
  };
  return { reload, prepend, has: (id) => state.items.some((movement) => movement.id === id) };
}
