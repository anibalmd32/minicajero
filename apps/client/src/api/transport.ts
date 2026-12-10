import { isServerUnreachable, networkError, toApiError } from "./api-error";
import { apiUrl } from "./api-url";
import { pathWithQuery, type QueryParams } from "./query";
import { readBody } from "./read-body";
import { type HttpMethod, isMutation, requestInit } from "./request-init";
import type { RetryPolicy } from "./retry-policy";

/** Petición a la API. `idempotencyKey` permite reutilizar la clave en un reintento manual. */
export type ApiCall = {
  method: HttpMethod;
  path: string;
  body?: unknown;
  query?: QueryParams | undefined;
  idempotencyKey?: string | undefined;
  retry?: RetryPolicy;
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
};

/** Ejecuta una petición: devuelve la respuesta o lanza `ApiError`. */
export type Transport = <T>(call: ApiCall) => Promise<ApiResponse<T>>;

async function attempt<T>(config: TransportConfig, url: string, init: RequestInit): Promise<ApiResponse<T>> {
  let response: Response;
  try {
    response = await config.fetch(url, init);
  } catch {
    throw networkError();
  }
  const data = await readBody(response);
  if (!response.ok) throw toApiError(response.status, data);
  return { data: data as T, replayed: response.headers.get("idempotent-replayed") === "true" };
}

async function withRetries<T>(config: TransportConfig, policy: RetryPolicy, run: () => Promise<T>): Promise<T> {
  for (let retry = 0; ; retry += 1) {
    try {
      return await run();
    } catch (error) {
      if (!isServerUnreachable(error) || retry + 1 >= policy.attempts) throw error;
      await config.sleep(policy.delayMs(retry + 1));
    }
  }
}

/** Crea el transporte: misma `Idempotency-Key` en todos los intentos de una mutación. */
export function createTransport(config: TransportConfig): Transport {
  return async <T>(call: ApiCall) => {
    const key = isMutation(call.method) ? (call.idempotencyKey ?? config.newKey()) : null;
    const url = apiUrl(pathWithQuery(call.path, call.query), config.baseUrl);
    const run = async () => {
      const init = requestInit({
        method: call.method,
        body: call.body,
        token: await config.token(),
        idempotencyKey: key,
        credentials: config.credentials,
      });
      return attempt<T>(config, url, init);
    };
    return withRetries(config, call.retry ?? config.retry, run);
  };
}
