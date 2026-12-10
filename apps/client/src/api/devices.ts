import { apiRequest } from "./api";
import type { DeviceBody } from "./generated/DeviceBody";
import type { LinkCodeBody } from "./generated/LinkCodeBody";

export type { DeviceBody } from "./generated/DeviceBody";
export type { DeviceId } from "./generated/DeviceId";
export type { DeviceLinkedPayload } from "./generated/DeviceLinkedPayload";
export type { DeviceRevokedPayload } from "./generated/DeviceRevokedPayload";
export type { LinkCodeBody } from "./generated/LinkCodeBody";

/** Dispositivos vinculados al negocio. */
export function listDevices(): Promise<DeviceBody[]> {
  return apiRequest<DeviceBody[]>("GET", "/devices");
}

/** Crea un código de vínculo de 10 minutos y un solo uso. */
export function createLinkCode(): Promise<LinkCodeBody> {
  return apiRequest<LinkCodeBody>("POST", "/devices/link-codes", undefined, undefined, { safeToRepeat: false });
}

/** Cambia el nombre de un dispositivo. */
export function renameDevice(id: string, name: string): Promise<DeviceBody> {
  return apiRequest<DeviceBody>("PATCH", `/devices/${encodeURIComponent(id)}`, { name });
}

/** Desvincula un dispositivo: cierra su sesión y libera su cupo. */
export function revokeDevice(id: string): Promise<void> {
  return apiRequest<void>("DELETE", `/devices/${encodeURIComponent(id)}`);
}
