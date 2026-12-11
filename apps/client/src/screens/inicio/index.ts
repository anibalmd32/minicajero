import { errorMessage } from "../../api/api-error";
import { type Dashboard, getDashboard } from "../../api/dashboard";
import { listStockMovements } from "../../api/stock-movements";
import { onEvent, onResync } from "../../realtime/bus";
import { scheduleAtBusinessMidnight } from "../../ui/business-day";
import { createCoalescedLoad } from "../../ui/coalesced-load";
import { currentSession } from "../../ui/current-session";
import { MONEY_CHANGE_EVENT } from "../../ui/money-preferences";
import { renderChart } from "./chart-view";
import { DASHBOARD_EVENTS } from "./dashboard-live";
import { todayText } from "./dashboard-text";
import { dashboardElements } from "./elements";
import { renderKpis } from "./kpis-view";
import { renderDebtors, renderMovements } from "./lists-view";
import { renderSetup } from "./setup-view";

const LIVE_WAIT_MS = 2000;
const MOVEMENTS_SHOWN = 5;

const elements = dashboardElements();
let dashboard: Dashboard | null = null;

function render(data: Dashboard): void {
  elements.date.textContent = todayText(data.today);
  renderSetup(elements, data);
  renderKpis(elements, data);
  renderChart(elements, data);
  renderDebtors(elements, data);
}

async function load(): Promise<void> {
  try {
    const [data, movements] = await Promise.all([getDashboard(), listStockMovements({}, null, MOVEMENTS_SHOWN)]);
    dashboard = data;
    render(data);
    renderMovements(elements, movements.items);
    elements.error.classList.add("hidden");
    elements.page.setAttribute("aria-busy", "false");
  } catch (error) {
    elements.errorText.textContent = errorMessage(error);
    elements.error.classList.toggle("hidden", dashboard !== null);
  }
}

const loader = createCoalescedLoad(load);
const liveLoader = createCoalescedLoad(loader.now, LIVE_WAIT_MS);

for (const type of DASHBOARD_EVENTS) onEvent(type, () => void liveLoader.request());
onResync(() => void loader.now());
window.addEventListener(MONEY_CHANGE_EVENT, () => dashboard && render(dashboard));
elements.retry.addEventListener("click", () => void loader.now());
void currentSession().then((session) => {
  if (session) elements.business.textContent = session.business.name;
});
scheduleAtBusinessMidnight(() => void loader.now());
void loader.now();
