import { apiRequest, type RequestOptions } from "./api";
import type { SettingsBody } from "./generated/SettingsBody";

export type { DisplayCurrency } from "./generated/DisplayCurrency";
export type { SettingsBody } from "./generated/SettingsBody";

/** Configuración del negocio. */
export function getSettings(options?: RequestOptions): Promise<SettingsBody> {
  return apiRequest<SettingsBody>("GET", "/settings", undefined, undefined, options);
}
