import { deviceSession } from "../platform/device-session";
import { ApiError } from "./api-error";
import { callApi } from "./client";
import { loginUrl } from "./login-url";
import type { QueryParams } from "./query";
import type { HttpMethod } from "./request-init";

export { ApiError, errorMessage, type FieldErrors, isServerUnreachable } from "./api-error";
export type { QueryParams } from "./query";

/**
 * Opciones de una petición. Las pantallas de acceso desactivan la redirección del 401. `safeToRepeat: false` es
 * para las rutas sin `Idempotency-Key` en el servidor: no se reintentan solas.
 */
export type RequestOptions = {
  idempotencyKey?: string;
  redirectOnUnauthorized?: boolean;
  safeToRepeat?: boolean;
  timeoutMs?: number;
};

/** Borra la sesión local y lleva a la página de acceso recordando la página actual. */
export async function endLocalSession(reason?: string): Promise<void> {
  await deviceSession.clear();
  window.location.replace(loginUrl(window.location.pathname, window.location.search, reason));
}

/**
 * Llama a `/api/v1` + `path` y devuelve el cuerpo (o `undefined` en 204). Lanza `ApiError`. Un 401 borra la
 * sesión local y lleva a `/entrar?next=…` salvo que `redirectOnUnauthorized` sea `false`.
 */
export async function apiRequest<T>(
  method: HttpMethod,
  path: string,
  body?: unknown,
  query?: QueryParams,
  options: RequestOptions = {},
): Promise<T> {
  try {
    const { idempotencyKey, safeToRepeat, timeoutMs } = options;
    return (await callApi<T>({ method, path, body, query, idempotencyKey, safeToRepeat, timeoutMs })).data;
  } catch (error) {
    if (error instanceof ApiError && error.status === 401 && options.redirectOnUnauthorized !== false) {
      await endLocalSession();
    }
    throw error;
  }
}

/** Atajos por método sobre `apiRequest`. */
export const api = {
  get: <T>(path: string, query?: QueryParams) => apiRequest<T>("GET", path, undefined, query),
  post: <T>(path: string, body?: unknown, options?: RequestOptions) =>
    apiRequest<T>("POST", path, body, undefined, options),
  put: <T>(path: string, body: unknown, options?: RequestOptions) =>
    apiRequest<T>("PUT", path, body, undefined, options),
  patch: <T>(path: string, body: unknown, options?: RequestOptions) =>
    apiRequest<T>("PATCH", path, body, undefined, options),
  delete: <T = void>(path: string, options?: RequestOptions) =>
    apiRequest<T>("DELETE", path, undefined, undefined, options),
};
