import { ApiError, errorMessage } from "../../api/api-error";
import {
  type ExchangeRateOverview,
  getExchangeRate,
  refreshRate,
  setManualRate,
  setRateMode,
} from "../../api/exchange-rate";
import { onEvent, onResync } from "../../realtime/bus";
import { confirmAction } from "../../ui/confirm";
import { requiredElement, setText } from "../../ui/dom";
import { bindForm } from "../../ui/form/bind-form";
import { withBusyButton } from "../../ui/form/busy-button";
import { formatRate } from "../../ui/money";
import { numberForRequest, parseDecimalInput } from "../../ui/number-input";
import { describeRateStatus } from "../../ui/rate-status";
import { showToast } from "../../ui/toast";
import { mountRateHistory } from "./rate-history";
import { isLargeRateChange, largeChangeQuestion, manualRateProblem, overviewMeta, rateText } from "./rate-view";

function render(panel: HTMLElement, overview: ExchangeRateOverview): void {
  setText(panel, "[data-tasa-valor]", rateText(overview.rate));
  setText(panel, "[data-tasa-meta]", overviewMeta(overview));
  const view = describeRateStatus(overview, navigator.onLine, new Date());
  const status = panel.querySelector<HTMLElement>("[data-tasa-estado]");
  if (status) {
    status.textContent = view.detail;
    status.className = `mt-1 text-sm ${view.tone === "error" ? "text-error font-semibold" : view.tone === "warning" ? "text-amber-text" : "text-ink-soft"}`;
  }
  panel.querySelector("#tasa-automatica")?.classList.toggle("hidden", overview.mode !== "manual");
}

async function runRateAction(button: HTMLButtonElement, action: () => Promise<ExchangeRateOverview>, done: string) {
  try {
    const overview = await withBusyButton(button, action);
    showToast(
      overview.rate === null
        ? "Aún no hay tasa oficial. Revisa la conexión a internet."
        : `${done} Bs ${formatRate(overview.rate)} por $.`,
      overview.rate === null ? "warning" : "success",
    );
    return overview;
  } catch (error) {
    showToast(errorMessage(error), "error");
    return null;
  }
}

async function confirmsLargeChange(rate: number | null, current: number | null): Promise<boolean> {
  if (rate === null || current === null || !isLargeRateChange(rate, current)) return true;
  return confirmAction({
    title: "Confirmar tasa manual",
    message: largeChangeQuestion(rate, current),
    confirmText: "Fijar tasa",
    danger: true,
  });
}

type ManualForm = { show: (overview: ExchangeRateOverview) => void; currentRate: () => number | null };

function bindManualForm(form: HTMLFormElement, { show, currentRate }: ManualForm): void {
  bindForm(form, async (values) => {
    const text = values.rate ?? "";
    const problem = manualRateProblem(text);
    if (problem !== null) throw new ApiError(400, "Revisa la tasa", { rate: problem });
    const rate = parseDecimalInput(text);
    if (!(await confirmsLargeChange(rate, currentRate()))) return;
    const overview = await setManualRate(numberForRequest(rate, text) ?? text);
    form.reset();
    show(overview);
    showToast(`Tasa fijada: ${rateText(overview.rate)}`);
  });
}

/** Sección «Tasa de cambio»: tasa vigente, actualizar, volver a automática, tasa manual e historial, en vivo. */
export function mountRatePanel(panel: HTMLElement): void {
  const history = mountRateHistory(
    requiredElement(panel, "#lista-tasas", HTMLElement),
    requiredElement(document, "#fila-tasa", HTMLTemplateElement),
  );
  let last: ExchangeRateOverview | null = null;
  const show = (overview: ExchangeRateOverview) => {
    last = overview;
    render(panel, overview);
    void history.reload();
  };
  const load = () => getExchangeRate().then(show, () => setText(panel, "[data-tasa-meta]", "No se pudo leer la tasa."));
  const refresh = requiredElement(panel, "#tasa-actualizar", HTMLButtonElement);
  const auto = requiredElement(panel, "#tasa-automatica", HTMLButtonElement);
  refresh.addEventListener(
    "click",
    () => void runRateAction(refresh, refreshRate, "Tasa al día:").then((o) => o && show(o)),
  );
  auto.addEventListener(
    "click",
    () => void runRateAction(auto, () => setRateMode("auto"), "Tasa automática:").then((o) => o && show(o)),
  );
  const manualForm = requiredElement(panel, "#tasa-formulario", HTMLFormElement);
  bindManualForm(manualForm, { show, currentRate: () => last?.rate ?? null });
  onEvent("rate.changed", () => void load());
  onResync(() => void load());
  window.addEventListener("online", () => void load());
  window.addEventListener("offline", () => last && render(panel, last));
  void load();
}
