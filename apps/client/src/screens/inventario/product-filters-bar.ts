import { debounce } from "../../ui/debounce";
import { replaceUrlParams } from "../../ui/url-state";
import type { InventoryElements } from "./elements";
import {
  FILTER_PARAM,
  filterSlug,
  filtersFromSearch,
  type ProductFilters,
  parseFilter,
  SEARCH_PARAM,
} from "./product-filters";

const SEARCH_WAIT_MS = 250;

/** Búsqueda y filtro vigentes, y cómo cambiarlos desde fuera (escáner, estado vacío). */
export type FiltersBar = {
  current: () => ProductFilters;
  set: (next: ProductFilters) => Promise<void>;
  onEnter: (handler: (q: string) => Promise<void>) => void;
};

function radios(elements: InventoryElements): HTMLInputElement[] {
  return [...elements.filtersForm.querySelectorAll<HTMLInputElement>('input[name="filtro"]')];
}

function showFilters(elements: InventoryElements, filters: ProductFilters): void {
  elements.searchInput.value = filters.q;
  for (const radio of radios(elements)) radio.checked = radio.value === filters.filter;
}

function readFilters(elements: InventoryElements): ProductFilters {
  const checked = radios(elements).find((radio) => radio.checked);
  return { q: elements.searchInput.value.trim(), filter: parseFilter(checked?.value ?? "all") };
}

/**
 * Conecta la búsqueda (250 ms de pausa) y los filtros. Enter pasa la búsqueda a `onEnter` (el lector USB escribe
 * el código y pulsa Enter). Cada cambio guarda los filtros en la URL y vuelve a la primera página.
 */
export function bindFiltersBar(elements: InventoryElements, goTo: (offset: number) => Promise<void>): FiltersBar {
  let filters = filtersFromSearch(window.location.search);
  let enterHandler: (q: string) => Promise<void> = async () => undefined;
  showFilters(elements, filters);
  const apply = async () => {
    const next = readFilters(elements);
    if (next.q === filters.q && next.filter === filters.filter) return;
    filters = next;
    replaceUrlParams({ [SEARCH_PARAM]: next.q, [FILTER_PARAM]: filterSlug(next.filter) });
    await goTo(0);
  };
  const search = debounce(() => void apply(), SEARCH_WAIT_MS);
  elements.searchInput.addEventListener("input", search);
  for (const radio of radios(elements)) radio.addEventListener("change", search.flush);
  elements.filtersForm.addEventListener("submit", (event) => {
    event.preventDefault();
    search.cancel();
    void enterHandler(elements.searchInput.value.trim());
  });
  const set = async (next: ProductFilters) => {
    search.cancel();
    showFilters(elements, next);
    await apply();
  };
  return { current: () => filters, set, onEnter: (handler) => (enterHandler = handler) };
}
