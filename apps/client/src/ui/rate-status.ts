import type { ExchangeRateOverview } from "../api/generated/ExchangeRateOverview";
import { formatWhen } from "./date-format";

/** Tono del indicador: color semántico del punto de estado. */
export type StatusTone = "success" | "warning" | "error" | "neutral";

/** Cómo se muestra el estado de la tasa en la barra. */
export type RateStatusView = { tone: StatusTone; label: string; detail: string };

const OFFLINE_DETAIL = "Sin conexión a internet: la tasa podría no estar actualizada";

function lastUpdate(overview: ExchangeRateOverview, now: Date): string {
  const at = overview.status.last_success_at ?? overview.updated_at;
  if (at === null) return "";
  const when = formatWhen(new Date(at), now);
  return ` Última actualización: ${when}${when.endsWith(".") ? "" : "."}`;
}

function missingView(syncing: boolean): RateStatusView {
  if (syncing) return { tone: "neutral", label: "Buscando tasa", detail: "Consultando la tasa oficial." };
  return { tone: "error", label: "Sin tasa", detail: "No hay tasa. Fija una tasa manual para poder vender." };
}

/**
 * Estado de la tasa para la barra. Sin conexión en el navegador o con la última sincronización fallida avisa
 * en amarillo que la tasa podría no estar actualizada; al día, en verde con la hora.
 */
export function describeRateStatus(overview: ExchangeRateOverview, browserOnline: boolean, now: Date): RateStatusView {
  if (overview.rate === null) return missingView(overview.status.syncing);
  if (overview.mode === "manual") {
    return {
      tone: "neutral",
      label: "Tasa manual",
      detail: "Tasa fijada a mano. No cambia sola hasta volver a automática.",
    };
  }
  if (!browserOnline || !overview.status.online) {
    return { tone: "warning", label: "Sin conexión", detail: `${OFFLINE_DETAIL}.${lastUpdate(overview, now)}` };
  }
  if (overview.status.stale) {
    return {
      tone: "warning",
      label: "Sin actualizar",
      detail: `La tasa tiene más de 6 horas.${lastUpdate(overview, now)}`,
    };
  }
  return { tone: "success", label: "Actualizada", detail: `Tasa oficial actualizada.${lastUpdate(overview, now)}` };
}

/** Estado cuando el servidor respondió con un error al consultar la tasa. */
export const FAILED_RATE_VIEW: RateStatusView = {
  tone: "warning",
  label: "Sin datos",
  detail: "No se pudo consultar la tasa. MiniCajero lo intentará de nuevo.",
};

/** Estado cuando no se pudo consultar la tasa con el servidor. */
export const UNREACHABLE_RATE_VIEW: RateStatusView = {
  tone: "warning",
  label: "Sin conexión",
  detail: "No hay conexión con MiniCajero: la tasa podría no estar actualizada.",
};
