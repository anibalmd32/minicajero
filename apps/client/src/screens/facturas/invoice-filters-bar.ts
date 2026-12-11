import type { InvoiceStatus } from "../../api/generated/InvoiceStatus";
import { type Debounced, debounce } from "../../ui/debounce";
import { replaceUrlParams } from "../../ui/url-state";
import type { InvoiceElements } from "./elements";
import {
  type DatePreset,
  filtersFromSearch,
  filtersToParams,
  type InvoiceFilters,
  presetRange,
} from "./invoice-filters";

const SEARCH_WAIT_MS = 250;
const NO_FILTERS: InvoiceFilters = { q: "", status: null, customerId: null, from: "", to: "" };

/** Filtros vigentes, cómo quitarlos y cómo quitar el del cliente. */
export type FiltersBar = { current: () => InvoiceFilters; clear: () => void; clearCustomer: () => void };

function readControls(elements: InvoiceElements, customerId: string | null): InvoiceFilters {
  const checked = elements.statusInputs.find((input) => input.checked)?.value ?? "";
  const [from, to] = [elements.fromInput.value, elements.toInput.value];
  const swapped = from !== "" && to !== "" && from > to;
  return {
    q: elements.searchInput.value.trim(),
    status: checked === "" ? null : (checked as InvoiceStatus),
    customerId,
    from: swapped ? to : from,
    to: swapped ? from : to,
  };
}

function writeControls(elements: InvoiceElements, filters: InvoiceFilters): void {
  elements.searchInput.value = filters.q;
  for (const input of elements.statusInputs) input.checked = input.value === (filters.status ?? "");
  elements.fromInput.value = filters.from;
  elements.toInput.value = filters.to;
  elements.clearDates.classList.toggle("hidden", filters.from === "" && filters.to === "");
}

function setDates(elements: InvoiceElements, from: string, to: string): void {
  elements.fromInput.value = from;
  elements.toInput.value = to;
}

function bindDates(elements: InvoiceElements, search: Debounced): void {
  for (const button of elements.presetButtons) {
    button.addEventListener("click", () => {
      const range = presetRange(button.dataset.rango as DatePreset, new Date());
      setDates(elements, range.from, range.to);
      search.flush();
    });
  }
  elements.clearDates.addEventListener("click", () => {
    setDates(elements, "", "");
    search.flush();
    elements.fromInput.focus();
  });
}

function bindInputs(elements: InvoiceElements, search: Debounced): void {
  elements.searchInput.addEventListener("input", search);
  elements.fromInput.addEventListener("input", search);
  elements.toInput.addEventListener("input", search);
  elements.form.addEventListener("change", (event) => {
    const target = event.target;
    if (target !== elements.searchInput && target !== elements.fromInput && target !== elements.toInput) {
      search.flush();
    }
  });
  elements.form.addEventListener("submit", (event) => {
    event.preventDefault();
    search.flush();
  });
  bindDates(elements, search);
}

/** Conecta búsqueda (250 ms), estado, fechas y atajos. Cada cambio va a la URL y a la primera página. */
export function bindFiltersBar(elements: InvoiceElements, goTo: (offset: number) => Promise<void>): FiltersBar {
  let filters = filtersFromSearch(window.location.search);
  writeControls(elements, filters);
  const commit = (next: InvoiceFilters) => {
    filters = next;
    writeControls(elements, filters);
    replaceUrlParams(filtersToParams(filters));
    elements.customerChip.classList.toggle("hidden", filters.customerId === null);
    void goTo(0);
  };
  const search = debounce(() => {
    const next = readControls(elements, filters.customerId);
    if (JSON.stringify(next) !== JSON.stringify(filters)) commit(next);
  }, SEARCH_WAIT_MS);
  bindInputs(elements, search);
  const clear = () => {
    search.cancel();
    commit(NO_FILTERS);
    elements.searchInput.focus();
  };
  return { current: () => filters, clear, clearCustomer: () => commit({ ...filters, customerId: null }) };
}
