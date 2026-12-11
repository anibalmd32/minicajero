import { errorMessage } from "../../api/api-error";
import type { ProductBody } from "../../api/generated/ProductBody";
import { listProducts } from "../../api/products";
import { setText } from "../../ui/dom";
import { showResultsView } from "./results-view";
import type { SaleScreen } from "./sale-screen";

const RESULTS_LIMIT = 24;

/** Búsqueda de productos: solo cuenta la última respuesta y conserva el stock que llegó mientras tanto. */
export type SearchRequests = {
  run: (query: string) => Promise<ProductBody[] | null>;
  noteStock: (productId: string, stock: number) => void;
  busy: () => boolean;
};

function applySeenStock(items: ProductBody[], seen: Map<string, number>): ProductBody[] {
  return items.map((item) => {
    const stock = seen.get(item.id);
    return stock === undefined ? item : { ...item, stock };
  });
}

function showFailure(screen: SaleScreen, error: unknown): void {
  if (screen.state.results.length > 0) {
    screen.status(`No se pudo buscar. ${errorMessage(error)}`, "error");
    return;
  }
  setText(
    screen.elements.resultsZone,
    "[data-resultados-error]",
    `No se pudieron cargar los productos. ${errorMessage(error)}`,
  );
  showResultsView(screen, "error");
}

/** Crea las búsquedas de la pantalla. La primera muestra el esqueleto; las demás dejan ver lo anterior. */
export function createSearchRequests(screen: SaleScreen): SearchRequests {
  let latest = 0;
  let inFlight = 0;
  let seen = new Map<string, number>();
  const run = async (query: string) => {
    const id = ++latest;
    inFlight += 1;
    seen = new Map();
    if (screen.state.resultsQuery === null) showResultsView(screen, "loading");
    try {
      const page = await listProducts({ q: query, active: true, limit: RESULTS_LIMIT, offset: 0 });
      const items = applySeenStock(page.items, seen);
      if (id !== latest) return items;
      const sameQuery = query === screen.state.resultsQuery;
      Object.assign(screen.state, { results: items, resultsQuery: query, resultsTotal: page.total });
      if (!sameQuery) screen.state.activeIndex = -1;
      screen.renderResults();
      return items;
    } catch (error) {
      if (id === latest) showFailure(screen, error);
      return null;
    } finally {
      inFlight -= 1;
    }
  };
  return { run, noteStock: (productId, stock) => seen.set(productId, stock), busy: () => inFlight > 0 };
}
