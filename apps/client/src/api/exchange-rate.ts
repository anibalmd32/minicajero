import { apiRequest, type RequestOptions } from "./api";
import type { ExchangeRateOverview } from "./generated/ExchangeRateOverview";

export type { ExchangeRateOverview } from "./generated/ExchangeRateOverview";
export type { RateBody } from "./generated/RateBody";
export type { RateMode } from "./generated/RateMode";
export type { RateSyncStatusBody } from "./generated/RateSyncStatusBody";

/** Tasa vigente y estado de su sincronización. */
export function getExchangeRate(options?: RequestOptions): Promise<ExchangeRateOverview> {
  return apiRequest<ExchangeRateOverview>("GET", "/exchange-rate", undefined, undefined, options);
}
