import { debounce } from "../../ui/debounce";
import { replaceUrlParams } from "../../ui/url-state";
import { type CustomerFilters, DEBTORS_PARAM, filtersFromSearch, SEARCH_PARAM } from "./customer-filters";
import type { CustomerElements } from "./elements";

const SEARCH_WAIT_MS = 250;

/** Filtros vigentes y cómo quitarlos. */
export type FiltersBar = { current: () => CustomerFilters; clear: () => void };

/**
 * Conecta la búsqueda (250 ms de pausa, Enter la aplica ya) y «Solo deudores». Cada cambio guarda los filtros en
 * la URL y vuelve a la primera página con `goTo(0)`.
 */
export function bindFiltersBar(elements: CustomerElements, goTo: (offset: number) => Promise<void>): FiltersBar {
  let filters = filtersFromSearch(window.location.search);
  elements.searchInput.value = filters.q;
  elements.debtorsToggle.checked = filters.debtorsOnly;
  const apply = () => {
    const next = { q: elements.searchInput.value.trim(), debtorsOnly: elements.debtorsToggle.checked };
    if (next.q === filters.q && next.debtorsOnly === filters.debtorsOnly) return;
    filters = next;
    replaceUrlParams({ [SEARCH_PARAM]: next.q, [DEBTORS_PARAM]: next.debtorsOnly });
    void goTo(0);
  };
  const search = debounce(apply, SEARCH_WAIT_MS);
  elements.searchInput.addEventListener("input", search);
  elements.debtorsToggle.addEventListener("change", search.flush);
  elements.filtersForm.addEventListener("submit", (event) => {
    event.preventDefault();
    search.flush();
  });
  const clear = () => {
    elements.searchInput.value = "";
    elements.debtorsToggle.checked = false;
    search.flush();
    elements.searchInput.focus();
  };
  return { current: () => filters, clear };
}
