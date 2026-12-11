import type { ExchangeRateOverview, RateSource } from "../../api/exchange-rate";
import { formatDateTime } from "../../ui/date-format";
import { formatRate } from "../../ui/money";
import { countDecimals, parseDecimalInput } from "../../ui/number-input";

const SOURCE_LABELS: Record<RateSource, string> = { api: "Oficial", manual: "Manual" };
const MAX_DECIMALS = 4;

/** Nombre del origen de una tasa. */
export function sourceLabel(source: RateSource): string {
  return SOURCE_LABELS[source];
}

/** Tasa como se lee: `Bs 236,4575 por $`, o `—` si no hay. */
export function rateText(rate: number | null): string {
  return rate === null ? "—" : `Bs ${formatRate(rate)} por $`;
}

/** Modo, origen y hora de la tasa vigente. */
export function overviewMeta(overview: ExchangeRateOverview): string {
  if (overview.rate === null || overview.source === null) return "Aún no hay tasa registrada.";
  const mode = overview.mode === "manual" ? "Modo manual" : "Modo automático";
  const updated = overview.updated_at ? ` · ${formatDateTime(new Date(overview.updated_at))}` : "";
  return `${mode} · Origen: ${SOURCE_LABELS[overview.source].toLowerCase()}${updated}`;
}

/** Problema de la tasa manual escrita, o `null` si se puede enviar. */
export function manualRateProblem(text: string): string | null {
  const rate = parseDecimalInput(text);
  if (rate === null) return "Escribe la tasa";
  if (Number.isNaN(rate) || rate <= 0) return "Escribe una tasa mayor que 0, por ejemplo 236,45";
  if (countDecimals(rate) > MAX_DECIMALS) return "Usa como máximo 4 decimales";
  return null;
}
