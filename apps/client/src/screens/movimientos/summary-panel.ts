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

/** Resumen de hoy: entradas, salidas y productos en stock bajo, al día con cada movimiento. */
export function mountDaySummary(panel: HTMLElement): void {
  let today = businessDate(new Date());
  let movements: StockMovementBody[] = [];
  let threshold = 0;
  const render = () => {
    const summary = daySummary(movements, today, threshold);
    setText(panel, "[data-entraron]", unitsLabel(summary.unitsIn));
    setText(panel, "[data-salieron]", unitsLabel(summary.unitsOut));
    setText(panel, "[data-bajos]", productsLabel(summary.lowStockProducts));
  };
  const load = async () => {
    today = businessDate(new Date());
    const [items, settings] = await Promise.all([todayMovements(today), getSettings()]);
    movements = items;
    threshold = settings.low_stock_threshold;
    render();
  };
  onEvent("stock.moved", (moved, meta) => {
    if (businessDate(new Date()) !== today) return void load().catch(() => undefined);
    movements = [...movements, movementFromEvent(moved, meta.createdAt)];
    render();
  });
  onEvent("settings.changed", (change) => {
    threshold = change.settings.low_stock_threshold;
    render();
  });
  onResync(() => void load().catch(() => undefined));
  void load().catch(() => undefined);
}
