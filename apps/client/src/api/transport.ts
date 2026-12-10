import { isOutcomeUnknown, isServerUnreachable, networkError, toApiError } from "./api-error";
import { apiUrl } from "./api-url";
import { createPendingKeys, mutationFingerprint } from "./pending-keys";
import { pathWithQuery, type QueryParams } from "./query";
import { readBody } from "./read-body";
import { type HttpMethod, isMutation, requestInit } from "./request-init";
import { NO_RETRY_POLICY, type RetryPolicy } from "./retry-policy";

/**
 * Petición a la API. `idempotencyKey` fija la clave a mano. `safeToRepeat: false` marca las rutas que el servidor
 * no protege con `Idempotency-Key` (acceso y códigos de vínculo): no se reintentan solas.
 */
export type ApiCall = {
  method: HttpMethod;
  path: string;
  body?: unknown;
  query?: QueryParams | undefined;
  idempotencyKey?: string | undefined;
  safeToRepeat?: boolean | undefined;
  timeoutMs?: number | undefined;
};

/** Respuesta correcta: cuerpo y si el servidor la repitió por idempotencia. */
export type ApiResponse<T> = { data: T; replayed: boolean };

/** Dependencias del transporte, inyectables para probarlo sin red. */
export type TransportConfig = {
  fetch: (url: string, init: RequestInit) => Promise<Response>;
  baseUrl: string;
  credentials: RequestCredentials;
  token: () => Promise<string | null>;
  newKey: () => string;
  sleep: (ms: number) => Promise<void>;
  retry: RetryPolicy;
  timeoutMs: number;
  abortAfter: (ms: number) => AbortSignal;
};

/** Ejecuta una petición: devuelve la respuesta o lanza `ApiError`. */
export type Transport = <T>(call: ApiCall) => Promise<ApiResponse<T>>;

async function attempt<T>(config: TransportConfig, url: string, init: RequestInit): Promise<ApiResponse<T>> {
  let response: Response;
  let data: unknown;
  try {
    response = await config.fetch(url, init);
    data = await readBody(response);
  } catch {
    throw networkError();
  }
  if (!response.ok) throw toApiError(response.status, data, response.headers.get("retry-after"));
  if (typeof data === "string") throw networkError();
  return { data: data as T, replayed: response.headers.get("idempotent-replayed") === "true" };
}

function waitBeforeRetry(error: unknown, policy: RetryPolicy, retry: number): number {
  return isServerUnreachable(error) ? policy.delayMs(retry) : 1000;
}

async function withRetries<T>(config: TransportConfig, policy: RetryPolicy, run: () => Promise<T>): Promise<T> {
  for (let retry = 1; ; retry += 1) {
    try {
      return await run();
    } catch (error) {
      if (!isOutcomeUnknown(error) || retry >= policy.attempts) throw error;
      await config.sleep(waitBeforeRetry(error, policy, retry));
    }
  }
}

/**
 * Crea el transporte. Una mutación lleva la misma `Idempotency-Key` en todos sus intentos, y también si se repite
 * tras quedar sin respuesta. Cada intento tiene un plazo: una red colgada cuenta como falta de conexión.
 */
export function createTransport(config: TransportConfig): Transport {
  const pending = createPendingKeys();
  return async <T>(call: ApiCall) => {
    const url = apiUrl(pathWithQuery(call.path, call.query), config.baseUrl);
    const repeatable = call.safeToRepeat !== false;
    const fingerprint = mutationFingerprint(call.method, url, call.body);
    const key = isMutation(call.method)
      ? (call.idempotencyKey ?? (repeatable ? pending.keyFor(fingerprint) : undefined) ?? config.newKey())
      : null;
    const run = async () => {
      const parts = { method: call.method, body: call.body, token: await config.token(), idempotencyKey: key };
      const signal = config.abortAfter(call.timeoutMs ?? config.timeoutMs);
      return attempt<T>(config, url, requestInit({ ...parts, credentials: config.credentials, signal }));
    };
    try {
      const response = await withRetries(config, repeatable ? config.retry : NO_RETRY_POLICY, run);
      pending.forget(fingerprint);
      return response;
    } catch (error) {
      if (key !== null && repeatable && isOutcomeUnknown(error)) pending.remember(fingerprint, key);
      else pending.forget(fingerprint);
      throw error;
    }
  };
}
