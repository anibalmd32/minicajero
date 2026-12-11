import { onServerStatus } from "../../api/server-status";
import { currentSession } from "../../ui/current-session";
import { bindCartActions } from "./cart-actions";
import { bindCharge } from "./charge";
import { bindCustomerPicker } from "./customer-picker";
import { holdEarlyInput } from "./early-input";
import { saleElements } from "./elements";
import { renderReview } from "./review-view";
import { createSalePersistence, type SalePersistence } from "./sale-persistence";
import { bindSaleRealtime } from "./sale-realtime";
import { refreshCartProducts, refreshCustomer, refreshSettings } from "./sale-refresh";
import type { SaleScreen } from "./sale-screen";
import { createSaleScreen } from "./sale-screen-factory";
import { onScannedCode } from "./scan";
import { bindSearch } from "./search-bind";
import { createSearchRequests } from "./search-request";
import { bindShortcuts } from "./shortcuts";

let scanHandler: ((code: string) => Promise<void>) | null = null;

/** Punto de extensión del escáner de Android (T-061): agrega el producto del código a la venta. */
export const handleScannedCode = (code: string): Promise<void> => scanHandler?.(code) ?? Promise.resolve();

function followOutsideChanges(screen: SaleScreen, persistence: SalePersistence): void {
  persistence.onExternalChange((sale) => {
    screen.state.sale = sale;
    screen.render();
    screen.renderResults();
  });
  for (const event of ["online", "offline"]) window.addEventListener(event, screen.render);
  onServerStatus(screen.render);
}

async function start(): Promise<void> {
  const elements = saleElements();
  const releaseEarlyInput = holdEarlyInput(elements.searchForm, elements.searchInput);
  const session = await currentSession();
  if (!session) return;
  const persistence = createSalePersistence(session.business.id);
  const screen = createSaleScreen(elements, persistence);
  const search = createSearchRequests(screen);
  bindSearch(screen, search);
  bindCartActions(screen);
  bindCustomerPicker(screen);
  const charge = bindCharge(screen);
  elements.chargeButton.addEventListener("click", charge);
  elements.summaryCharge.addEventListener("click", charge);
  bindShortcuts(screen, charge);
  bindSaleRealtime(screen, search, () => {
    if (elements.dialog.open) renderReview(screen);
  });
  followOutsideChanges(screen, persistence);
  scanHandler = (code) => onScannedCode(screen, code);
  screen.render();
  if (window.matchMedia("(pointer: fine)").matches) elements.searchInput.focus();
  void search.run("");
  releaseEarlyInput();
  void refreshSettings(screen);
  void refreshCartProducts(screen);
  void refreshCustomer(screen);
}

void start();
