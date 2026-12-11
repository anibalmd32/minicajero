import { api, apiRequest, type RequestOptions } from "./api";
import type { ExchangeRateOverview } from "./generated/ExchangeRateOverview";
import type { RateHistoryPage } from "./generated/RateHistoryPage";
import type { RateMode } from "./generated/RateMode";

export type { ExchangeRateOverview } from "./generated/ExchangeRateOverview";
export type { RateBody } from "./generated/RateBody";
export type { RateHistoryItem } from "./generated/RateHistoryItem";
export type { RateHistoryPage } from "./generated/RateHistoryPage";
export type { RateMode } from "./generated/RateMode";
export type { RateSource } from "./generated/RateSource";
export type { RateSyncStatusBody } from "./generated/RateSyncStatusBody";

/** Tasa vigente y estado de su sincronización. */
export function getExchangeRate(options?: RequestOptions): Promise<ExchangeRateOverview> {
  return apiRequest<ExchangeRateOverview>("GET", "/exchange-rate", undefined, undefined, options);
}

/** Historial de tasas, de la más reciente a la más antigua. */
export function getRateHistory(limit: number, offset: number): Promise<RateHistoryPage> {
  return api.get<RateHistoryPage>("/exchange-rate/history", { limit, offset });
}

/** Fija una tasa manual (Bs por dólar) y pasa el negocio a modo manual. */
export function setManualRate(rate: number | string): Promise<ExchangeRateOverview> {
  return api.put<ExchangeRateOverview>("/exchange-rate/manual", { rate });
}

/** Cambia entre tasa automática y manual. */
export function setRateMode(mode: RateMode): Promise<ExchangeRateOverview> {
  return api.put<ExchangeRateOverview>("/exchange-rate/mode", { mode }, { timeoutMs: 40_000 });
}

/** Consulta ya la tasa oficial (una vez por minuto). */
export function refreshRate(): Promise<ExchangeRateOverview> {
  return api.post<ExchangeRateOverview>("/exchange-rate/refresh", undefined, { timeoutMs: 40_000 });
}
