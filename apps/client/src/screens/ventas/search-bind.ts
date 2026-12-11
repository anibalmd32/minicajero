import { debounce } from "../../ui/debounce";
import { parseQuantityPrefix } from "./cart";
import { addToCart } from "./cart-add";
import type { SaleScreen } from "./sale-screen";
import { createEnterHandler } from "./search-enter";
import type { SearchRequests } from "./search-request";

const SEARCH_WAIT_MS = 200;

function moveActive(screen: SaleScreen, step: number): void {
  const count = screen.state.results.length;
  if (count === 0) return;
  const current = screen.state.activeIndex;
  screen.state.activeIndex = current < 0 ? (step > 0 ? 0 : count - 1) : (current + step + count) % count;
  screen.renderResults();
  document.getElementById(`venta-resultado-${screen.state.activeIndex}`)?.scrollIntoView({ block: "nearest" });
}

function onResultClick(screen: SaleScreen, event: MouseEvent): void {
  const row = event.target instanceof Element ? event.target.closest<HTMLElement>("[data-index]") : null;
  const product = row ? screen.state.results[Number(row.dataset.index)] : undefined;
  if (!row || !product) return;
  screen.state.activeIndex = Number(row.dataset.index);
  const input = screen.elements.searchInput;
  const { quantity, query } = parseQuantityPrefix(input.value);
  if (addToCart(screen, product, quantity) === "added" && quantity > 1) input.value = query;
  if (window.matchMedia("(pointer: fine)").matches) input.focus({ preventScroll: true });
}

function keyHandler(screen: SaleScreen, search: SearchRequests, onEnter: () => void, debounced: () => void) {
  return (event: KeyboardEvent) => {
    if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      event.preventDefault();
      moveActive(screen, event.key === "ArrowDown" ? 1 : -1);
    } else if (event.key === "Enter" && !event.ctrlKey && !event.metaKey) {
      event.preventDefault();
      onEnter();
    } else if (event.key === "Escape" && screen.elements.searchInput.value !== "") {
      event.preventDefault();
      screen.elements.searchInput.value = "";
      debounced();
      void search.run("");
    }
  };
}

/** Conecta la búsqueda: escribir busca tras 200 ms, las flechas eligen, Enter agrega y Esc limpia. */
export function bindSearch(screen: SaleScreen, search: SearchRequests): void {
  const { searchInput, searchForm, results, resultsRetry } = screen.elements;
  const searchNow = () => void search.run(parseQuantityPrefix(searchInput.value).query);
  const debounced = debounce(searchNow, SEARCH_WAIT_MS);
  const onEnter = createEnterHandler(screen, search);
  searchInput.addEventListener("input", debounced);
  const onKey = keyHandler(screen, search, onEnter, debounced.cancel);
  searchInput.addEventListener("keydown", (event) => {
    if (event.key === "Enter") debounced.cancel();
    onKey(event);
  });
  searchForm.addEventListener("submit", (event) => event.preventDefault());
  results.addEventListener("mousedown", (event) => event.preventDefault());
  results.addEventListener("click", (event) => onResultClick(screen, event));
  resultsRetry.addEventListener("click", searchNow);
}
