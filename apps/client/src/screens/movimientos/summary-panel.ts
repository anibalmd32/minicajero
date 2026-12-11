import { getSettings } from "../../api/settings";
import { listStockMovements, type StockMovementBody } from "../../api/stock-movements";
import { onEvent, onResync } from "../../realtime/bus";
import { businessDate } from "../../ui/business-day";
import { setText } from "../../ui/dom";
import { formatInteger, unitsLabel } from "../../ui/number-input";
import { movementFromEvent } from "./movement-feed";
import { daySummary } from "./movement-summary";

const PAGE_SIZE = 200;
const MAX_PAGES = 25;
const RETRY_MS = 15_000;
const DAY_CHECK_MS = 60_000;

async function todayMovements(today: string): Promise<StockMovementBody[]> {
  const all: StockMovementBody[] = [];
  let cursor: string | null = null;
  for (let page = 0; page < MAX_PAGES; page += 1) {
    const feed = await listStockMovements({ from: today, to: today }, cursor, PAGE_SIZE);
    all.push(...feed.items);
    cursor = feed.next_cursor;
    if (cursor === null) break;
  }
  return all;
}

function productsLabel(count: number): string {
  return `${formatInteger(count)} ${count === 1 ? "producto" : "productos"}`;
}

type Summary = {
  day: string | null;
  movements: StockMovementBody[];
  arrivedWhileLoading: StockMovementBody[] | null;
  threshold: number;
};

function render(panel: HTMLElement, state: Summary): void {
  if (state.day === null) return;
  const summary = daySummary(state.movements, state.day, state.threshold);
  setText(panel, "[data-entraron]", unitsLabel(summary.unitsIn));
  setText(panel, "[data-salieron]", unitsLabel(summary.unitsOut));
  setText(panel, "[data-bajos]", productsLabel(summary.lowStockProducts));
}

/**
 * Carga el día de hoy. Mientras no termine bien, el resumen no muestra cifras parciales: los movimientos que
 * llegan en vivo se guardan y se suman a la respuesta. Si falla, lo intenta de nuevo a los 15 segundos.
 */
async function load(panel: HTMLElement, state: Summary): Promise<void> {
  const day = businessDate(new Date());
  state.arrivedWhileLoading = [];
  try {
    const [items, settings] = await Promise.all([todayMovements(day), getSettings()]);
    state.movements = [...items, ...(state.arrivedWhileLoading ?? [])];
    state.arrivedWhileLoading = null;
    state.threshold = settings.low_stock_threshold;
    state.day = day;
    render(panel, state);
  } catch {
    state.arrivedWhileLoading = null;
    window.setTimeout(() => void load(panel, state), RETRY_MS);
  }
}

/** Resumen de hoy: entradas, salidas y productos en stock bajo, al día con cada movimiento y al cambiar de día. */
export function mountDaySummary(panel: HTMLElement): void {
  const state: Summary = { day: null, movements: [], arrivedWhileLoading: null, threshold: 0 };
  const reload = () => void load(panel, state);
  onEvent("stock.moved", (moved, meta) => {
    const movement = movementFromEvent(moved, meta.createdAt);
    state.arrivedWhileLoading?.push(movement);
    state.movements.push(movement);
    render(panel, state);
  });
  onEvent("settings.changed", (change) => {
    state.threshold = change.settings.low_stock_threshold;
    render(panel, state);
  });
  onEvent("data.imported", reload);
  onResync(reload);
  window.setInterval(() => {
    if (state.day !== null && businessDate(new Date()) !== state.day) reload();
  }, DAY_CHECK_MS);
  reload();
}
