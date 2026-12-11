import { renderCart } from "./cart-view";
import { renderCustomer } from "./customer-view";
import type { SaleElements } from "./elements";
import { emptyMarks } from "./line-marks";
import { renderResults } from "./results-view";
import type { SalePersistence } from "./sale-persistence";
import type { SaleScreen, SaleState, StatusTone } from "./sale-screen";
import { afterCartChange } from "./sale-store";

const STATUS_CLEAR_MS = 5000;
const STATUS_TONES: Record<StatusTone, string> = {
  success: "text-success",
  warning: "text-amber-text",
  error: "text-error",
};

function frameScheduler(run: () => void): () => void {
  let scheduled = false;
  return () => {
    if (scheduled) return;
    scheduled = true;
    window.requestAnimationFrame(() => {
      scheduled = false;
      run();
    });
  };
}

function statusWriter(elements: SaleElements): SaleScreen["status"] {
  let timer: number | undefined;
  return (message, tone) => {
    window.clearTimeout(timer);
    elements.status.className = `mt-1 min-h-5 text-sm font-semibold break-words ${STATUS_TONES[tone]}`;
    elements.status.textContent = message;
    timer = window.setTimeout(() => {
      elements.status.textContent = "";
    }, STATUS_CLEAR_MS);
  };
}

function alertWriter(elements: SaleElements): SaleScreen["showAlert"] {
  return (message) => {
    elements.alert.textContent = message ?? "";
    elements.alert.classList.toggle("hidden", message === null);
  };
}

function initialState(persistence: SalePersistence): SaleState {
  return {
    sale: persistence.read(),
    marks: emptyMarks(),
    taxPercent: null,
    settingsFailed: false,
    results: [],
    resultsQuery: null,
    resultsTotal: 0,
    activeIndex: -1,
  };
}

/** Crea el contexto de la pantalla con el carrito guardado del negocio. */
export function createSaleScreen(elements: SaleElements, persistence: SalePersistence): SaleScreen {
  const state = initialState(persistence);
  const screen: SaleScreen = {
    elements,
    state,
    render: () => undefined,
    renderResults: frameScheduler(() => renderResults(screen)),
    status: statusWriter(elements),
    showAlert: alertWriter(elements),
    cartChanged: () => undefined,
    saved: () => undefined,
  };
  screen.render = frameScheduler(() => {
    renderCart(screen);
    renderCustomer(screen);
  });
  screen.saved = () => {
    persistence.write(state.sale);
    screen.render();
  };
  screen.cartChanged = () => {
    state.sale = afterCartChange(state.sale);
    screen.showAlert(null);
    screen.saved();
    screen.renderResults();
  };
  return screen;
}
