import { api, apiRequest, type RequestOptions } from "./api";
import type { SettingsBody } from "./generated/SettingsBody";

export type { DisplayCurrency } from "./generated/DisplayCurrency";
export type { SettingsBody } from "./generated/SettingsBody";
export type { SettingsChangedPayload } from "./generated/SettingsChangedPayload";

/** Cambio parcial de la configuración: solo se aplican los campos enviados. */
export type SettingsChange = Partial<Record<keyof SettingsBody, string | number | null>>;

/** Configuración del negocio. */
export function getSettings(options?: RequestOptions): Promise<SettingsBody> {
  return apiRequest<SettingsBody>("GET", "/settings", undefined, undefined, options);
}

/** Guarda los campos indicados de la configuración y devuelve la configuración completa. */
export function updateSettings(change: SettingsChange): Promise<SettingsBody> {
  return api.put<SettingsBody>("/settings", change);
}
