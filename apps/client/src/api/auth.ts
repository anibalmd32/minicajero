import { deviceSession } from "../platform/device-session";
import { isTauri, platform } from "../platform/runtime";
import { ApiError, apiRequest } from "./api";
import type { SessionBody } from "./generated/SessionBody";
import type { SessionCreatedBody } from "./generated/SessionCreatedBody";

export type { Platform } from "./generated/Platform";
export type { SessionBody } from "./generated/SessionBody";
export type { SessionBusiness } from "./generated/SessionBusiness";
export type { SessionCreatedBody } from "./generated/SessionCreatedBody";
export type { SessionDevice } from "./generated/SessionDevice";
export type { SessionUser } from "./generated/SessionUser";
export type { UserRole } from "./generated/UserRole";

/** Datos para activar una cuenta nueva con su clave. */
export type ActivateRequest = {
  key: string;
  business_name: string;
  email: string;
  password: string;
  device_name: string;
};
/** Datos para entrar con correo y contraseña. */
export type LoginRequest = { email: string; password: string; device_name: string };
/** Datos para vincular este dispositivo con un código. */
export type LinkRequest = { code: string; device_name: string };
/** Cambio de contraseña: cierra los demás dispositivos del negocio. */
export type PasswordChangeRequest = { current: string; new: string };

const AUTH_OPTIONS = { redirectOnUnauthorized: false };
const ONCE = { safeToRepeat: false };
const ACCESS_OPTIONS = { ...AUTH_OPTIONS, ...ONCE };

async function createSession(path: string, body: object): Promise<SessionBody> {
  const created = await apiRequest<SessionCreatedBody>(
    "POST",
    path,
    { ...body, platform: platform() },
    undefined,
    ACCESS_OPTIONS,
  );
  if (created.token !== undefined) await deviceSession.save(created.token);
  return created.session;
}

/** Activa la cuenta: crea el negocio, el dueño y este dispositivo. */
export const activate = (request: ActivateRequest) => createSession("/auth/activate", request);
/** Entra con correo y contraseña y da de alta este dispositivo. */
export const login = (request: LoginRequest) => createSession("/auth/login", request);
/** Vincula este dispositivo con un código de 8 caracteres. */
export const link = (request: LinkRequest) => createSession("/auth/link", request);

/** Sesión actual. Lanza `ApiError` 401 si no hay sesión, sin redirigir. */
export function getSession(): Promise<SessionBody> {
  return apiRequest<SessionBody>("GET", "/auth/session", undefined, undefined, AUTH_OPTIONS);
}

/**
 * Cierra la sesión en el servidor y borra la local. Un 401 significa que ya estaba cerrada. Si el servidor no lo
 * confirma, en la web lanza el error (la cookie seguiría viva); en la app borra el token local, que basta para salir.
 */
export async function logout(): Promise<void> {
  try {
    await apiRequest<void>("POST", "/auth/logout", undefined, undefined, AUTH_OPTIONS);
  } catch (error) {
    const alreadyOut = error instanceof ApiError && error.status === 401;
    if (!alreadyOut && !isTauri()) throw error;
  }
  await deviceSession.clear();
}

/** Cambia la contraseña del dueño. */
export function changePassword(request: PasswordChangeRequest): Promise<void> {
  return apiRequest<void>("POST", "/auth/password", request, undefined, ONCE);
}
