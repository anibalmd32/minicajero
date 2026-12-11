import { listDevices } from "../../api/devices";
import { getProduct, listProducts, type ProductBody } from "../../api/products";
import { debounce } from "../../ui/debounce";
import { productLabel } from "../../ui/product-label";
import { showToast } from "../../ui/toast";
import { replaceUrlParams } from "../../ui/url-state";
import type { MovementElements } from "./elements";
import {
  FILTER_PARAMS,
  filtersFromSearch,
  type MovementFilters,
  NO_FILTERS,
  parseReason,
  productChoice,
} from "./movement-filters";

const SUGGESTIONS = 8;

/** Filtros vigentes de la pantalla. */
export type MovementFiltersBar = { current: () => MovementFilters };

async function fillDevices(select: HTMLSelectElement, selected: string): Promise<void> {
  const devices = await listDevices().catch(() => []);
  select.append(...devices.map((device) => new Option(device.name, device.id, false, device.id === selected)));
}

async function suggestProducts(elements: MovementElements, found: Map<string, ProductBody>): Promise<void> {
  const page = await listProducts({ q: elements.product.value.trim(), limit: SUGGESTIONS, offset: 0 }).catch(
    () => null,
  );
  if (!page) return;
  for (const product of page.items) found.set(productLabel(product), product);
  elements.productOptions.replaceChildren(...page.items.map((product) => new Option(productLabel(product))));
}

function readControls(elements: MovementElements, productId: string): MovementFilters {
  return {
    productId,
    reason: parseReason(elements.reason.value),
    deviceId: elements.device.value,
    from: elements.from.value,
    to: elements.to.value,
  };
}

function showFilters(elements: MovementElements, filters: MovementFilters): void {
  elements.reason.value = filters.reason;
  elements.device.value = filters.deviceId;
  elements.from.value = filters.from;
  elements.to.value = filters.to;
}

function saveToUrl(filters: MovementFilters): void {
  const entries = Object.entries(FILTER_PARAMS).map(([key, param]) => [param, filters[key as keyof MovementFilters]]);
  replaceUrlParams(Object.fromEntries(entries));
}

/**
 * Campo de producto: solo filtra por un producto elegido de las sugerencias. Un texto que no es ninguna de ellas
 * se cambia por el producto aplicado, para que el campo nunca muestre un filtro que no está puesto.
 */
function bindProductField(elements: MovementElements, apply: (productId: string) => void, current: () => string) {
  const found = new Map<string, ProductBody>();
  let applied = "";
  const suggest = debounce(() => void suggestProducts(elements, found), 250);
  elements.product.addEventListener("input", suggest);
  elements.product.addEventListener("change", () => {
    const text = elements.product.value.trim();
    const choice = productChoice(text, found.get(text)?.id);
    if (choice === null) {
      elements.product.value = current() === "" ? "" : applied;
      showToast("Elige un producto de la lista", "info");
      return;
    }
    applied = text;
    apply(choice);
  });
  if (current() === "") return;
  void getProduct(current()).then(
    (product) => {
      applied = productLabel(product);
      elements.product.value = applied;
    },
    () => undefined,
  );
}

/** Conecta los filtros: cada cambio se guarda en la URL y llama a `onChange`. */
export function bindMovementFilters(elements: MovementElements, onChange: () => void): MovementFiltersBar {
  let filters = filtersFromSearch(window.location.search);
  showFilters(elements, filters);
  void fillDevices(elements.device, filters.deviceId);
  const apply = (productId: string) => {
    filters = readControls(elements, productId);
    saveToUrl(filters);
    onChange();
  };
  bindProductField(elements, apply, () => filters.productId);
  elements.filtersForm.addEventListener(
    "change",
    (event) => event.target !== elements.product && apply(filters.productId),
  );
  elements.filtersForm.addEventListener("submit", (event) => event.preventDefault());
  elements.clearButton.addEventListener("click", () => {
    showFilters(elements, NO_FILTERS);
    elements.product.value = "";
    apply("");
  });
  return { current: () => filters };
}
