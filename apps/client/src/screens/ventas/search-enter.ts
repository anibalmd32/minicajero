import type { ProductBody } from "../../api/generated/ProductBody";
import { parseQuantityPrefix, pickProductForEnter } from "./cart";
import { addToCart } from "./cart-add";
import type { SaleScreen } from "./sale-screen";
import type { SearchRequests } from "./search-request";

async function findTarget(screen: SaleScreen, search: SearchRequests, query: string) {
  const fresh = query === screen.state.resultsQuery && !search.busy() ? screen.state.results : await search.run(query);
  return fresh === null ? null : pickProductForEnter(fresh, query);
}

/** Deja la búsqueda lista para el siguiente código: vacía (si no se escribió nada más) y con el foco. */
function readyForNext(screen: SaleScreen, search: SearchRequests, text: string): void {
  const input = screen.elements.searchInput;
  if (input.value.trim() === text && text !== "") {
    input.value = "";
    void search.run("");
  }
  input.focus({ preventScroll: true });
}

async function addFromEnter(
  screen: SaleScreen,
  search: SearchRequests,
  text: string,
  chosen: ProductBody | undefined,
): Promise<void> {
  const { quantity, query } = parseQuantityPrefix(text);
  const target = chosen ?? (await findTarget(screen, search, query));
  if (target === null) return;
  if (target === undefined) {
    screen.status(`No se encontró ningún producto para «${query}».`, "error");
    if (screen.elements.searchInput.value.trim() === text) screen.elements.searchInput.select();
    return;
  }
  if (addToCart(screen, target, quantity) === "added") readyForNext(screen, search, text);
  else screen.elements.searchInput.select();
}

/**
 * Enter en la búsqueda (teclado o lector USB): agrega el producto elegido con las flechas, el de código exacto o
 * el primero. Los Enter seguidos se atienden en orden, uno tras otro, para que un lector rápido no pierda códigos.
 */
export function createEnterHandler(screen: SaleScreen, search: SearchRequests): () => void {
  let queue: Promise<void> = Promise.resolve();
  return () => {
    const text = screen.elements.searchInput.value.trim();
    const { query } = parseQuantityPrefix(text);
    const { activeIndex, resultsQuery, results } = screen.state;
    const chosen = activeIndex >= 0 && query === resultsQuery ? results[activeIndex] : undefined;
    if (query === "" && !chosen) {
      screen.status("Escribe o escanea un código, o elige un producto con las flechas.", "warning");
      return;
    }
    queue = queue.then(() => addFromEnter(screen, search, text, chosen));
  };
}
