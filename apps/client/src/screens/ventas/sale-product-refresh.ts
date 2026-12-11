import type { EntityChangedPayload } from "../../api/generated/EntityChangedPayload";
import { type KnownProducts, productChangeAction } from "./sale-live";
import { applyLineProduct, fetchProduct, markDeleted } from "./sale-refresh";
import type { SaleScreen } from "./sale-screen";
import type { SearchRequests } from "./search-request";

function knownProducts(screen: SaleScreen): KnownProducts {
  return {
    inCart: new Set(screen.state.sale.cart.lines.map((line) => line.product_id)),
    inResults: new Set(screen.state.results.map((product) => product.id)),
  };
}

async function refreshOne(screen: SaleScreen, id: string, known: KnownProducts): Promise<void> {
  const read = await fetchProduct(id);
  if (known.inCart.has(id)) applyLineProduct(screen, id, read);
  const index = screen.state.results.findIndex((product) => product.id === id);
  if (index >= 0 && read !== null && read !== "gone") screen.state.results[index] = read;
}

/**
 * Junta los `product.changed` de un cuadro: cada producto a la vista se lee una sola vez y la búsqueda se repite
 * una sola vez, aunque lleguen cientos de eventos al reconectar.
 */
export function createProductRefresher(screen: SaleScreen, search: SearchRequests, onChange: () => void) {
  const ids = new Set<string>();
  const pending = { research: false, scheduled: false };
  const flush = async () => {
    const batch = [...ids];
    ids.clear();
    pending.scheduled = false;
    if (pending.research) void search.run(screen.state.resultsQuery ?? "");
    pending.research = false;
    const known = knownProducts(screen);
    await Promise.all(batch.map((id) => refreshOne(screen, id, known)));
    screen.saved();
    screen.renderResults();
    onChange();
  };
  const notify = (change: EntityChangedPayload) => {
    const action = productChangeAction(change, knownProducts(screen));
    if (action.kind === "removed") markDeleted(screen, action.id);
    if (action.kind === "refresh") ids.add(action.id);
    if (action.kind === "research") pending.research = true;
    if (pending.scheduled || action.kind === "none" || action.kind === "removed") return;
    pending.scheduled = true;
    window.requestAnimationFrame(() => void flush());
  };
  return { notify };
}
