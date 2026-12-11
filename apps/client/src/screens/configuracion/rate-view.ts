import type { ExchangeRateOverview, RateSource } from "../../api/exchange-rate";
import { formatDateTime } from "../../ui/date-format";
import { formatRate } from "../../ui/money";
import { countDecimals, isAmbiguousThousands, parseDecimalInput } from "../../ui/number-input";

const SOURCE_LABELS: Record<RateSource, string> = { api: "Oficial", manual: "Manual" };
const MAX_DECIMALS = 4;
const LARGE_CHANGE_RATIO = 0.5;
const AMBIGUOUS_HINT = "Usa coma para los decimales: escribe 1.050,25 para mil cincuenta o 1,05 para uno con cinco.";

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

/**
 * Problema de la tasa manual escrita, o `null` si se puede enviar. `1.050` se rechaza como en 1.x: puede ser mil
 * cincuenta o uno con cinco, y una tasa mal leída cambia todos los montos en bolívares.
 */
export function manualRateProblem(text: string): string | null {
  if (isAmbiguousThousands(text)) return AMBIGUOUS_HINT;
  const rate = parseDecimalInput(text);
  if (rate === null) return "Escribe la tasa";
  if (Number.isNaN(rate) || rate <= 0) return "Escribe una tasa mayor que 0, por ejemplo 236,45";
  if (countDecimals(rate) > MAX_DECIMALS) return "Usa como máximo 4 decimales";
  return null;
}

/** Indica si la tasa nueva se aleja más de un 50 % de la vigente: se pide confirmación antes de fijarla. */
export function isLargeRateChange(rate: number, current: number | null): boolean {
  if (current === null || current <= 0) return false;
  return Math.abs(rate / current - 1) > LARGE_CHANGE_RATIO;
}

/** Pregunta de confirmación para una tasa muy distinta de la vigente. */
export function largeChangeQuestion(rate: number, current: number): string {
  return `La tasa Bs ${formatRate(rate)} es muy distinta de la vigente (Bs ${formatRate(current)}). ¿Seguro que quieres fijarla?`;
}
