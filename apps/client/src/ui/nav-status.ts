import { isServerUnreachable } from "../api/api-error";
import { type ExchangeRateOverview, getExchangeRate } from "../api/exchange-rate";
import { onServerStatus } from "../api/server-status";
import { onEvent, onResync } from "../realtime/bus";
import { formatRate } from "./money";
import { setCurrentRate } from "./money-preferences";
import {
  describeRateStatus,
  FAILED_RATE_VIEW,
  type RateStatusView,
  type StatusTone,
  UNREACHABLE_RATE_VIEW,
} from "./rate-status";

const POLL_EVERY_MS = 5 * 60 * 1000;

const DOT_CLASS: Record<StatusTone, string> = {
  success: "status-success",
  warning: "status-warning",
  error: "status-error",
  neutral: "bg-base-300",
};

type RateParts = { link: HTMLElement; dot: HTMLElement; value: HTMLElement; state: HTMLElement };

function rateParts(): RateParts | null {
  const link = document.querySelector<HTMLElement>("[data-tasa]");
  const dot = link?.querySelector<HTMLElement>("[data-tasa-punto]");
  const value = link?.querySelector<HTMLElement>("[data-tasa-valor]");
  const state = link?.querySelector<HTMLElement>("[data-tasa-estado]");
  return link && dot && value && state ? { link, dot, value, state } : null;
}

function render(parts: RateParts, view: RateStatusView, rate: number | null): void {
  const value = rate === null ? "Bs — / $" : `Bs ${formatRate(rate)} / $`;
  parts.dot.className = `status ${DOT_CLASS[view.tone]}`;
  parts.value.textContent = value;
  parts.state.textContent = view.label;
  parts.link.title = view.detail;
  parts.link.setAttribute("aria-label", `Tasa ${value}. ${view.detail}`);
}

/**
 * Monta el indicador de tasa y conexión de la barra: consulta al cargar, cada 5 minutos, al volver y en cuanto
 * otro dispositivo cambia la tasa.
 */
export function mountNavStatus(): void {
  const parts = rateParts();
  if (!parts) return;
  let last: ExchangeRateOverview | null = null;
  const show = () => {
    if (last) render(parts, describeRateStatus(last, navigator.onLine, new Date()), last.rate);
  };
  const load = async () => {
    try {
      last = await getExchangeRate({ redirectOnUnauthorized: false });
      setCurrentRate(last.rate);
      show();
    } catch (error) {
      if (isServerUnreachable(error)) render(parts, UNREACHABLE_RATE_VIEW, last?.rate ?? null);
      else if (last === null) render(parts, FAILED_RATE_VIEW, null);
    }
  };
  onEvent("rate.changed", () => void load());
  onResync(() => void load());
  window.addEventListener("offline", show);
  window.addEventListener("online", () => void load());
  document.addEventListener("visibilitychange", () => {
    if (document.visibilityState === "visible") void load();
  });
  onServerStatus((reachable) => (reachable ? void load() : render(parts, UNREACHABLE_RATE_VIEW, last?.rate ?? null)));
  window.setInterval(() => void load(), POLL_EVERY_MS);
  void load();
}
