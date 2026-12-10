/** Métodos HTTP que usa la API. */
export type HttpMethod = "GET" | "POST" | "PUT" | "PATCH" | "DELETE";

/** Datos de una petición ya resueltos para `fetch`. */
export type RequestParts = {
  method: HttpMethod;
  body: unknown;
  token: string | null;
  idempotencyKey: string | null;
  credentials: RequestCredentials;
  signal: AbortSignal;
};

const MUTATIONS = new Set<HttpMethod>(["POST", "PUT", "PATCH", "DELETE"]);

/** Indica si el método cambia datos y por tanto lleva `Idempotency-Key`. */
export function isMutation(method: HttpMethod): boolean {
  return MUTATIONS.has(method);
}

function requestHeaders(parts: RequestParts): Headers {
  const headers = new Headers({ Accept: "application/json" });
  if (parts.body !== undefined) headers.set("Content-Type", "application/json");
  if (parts.token !== null) headers.set("Authorization", `Bearer ${parts.token}`);
  if (parts.idempotencyKey !== null) headers.set("Idempotency-Key", parts.idempotencyKey);
  return headers;
}

/** `RequestInit` de una petición JSON con sesión e idempotencia. */
export function requestInit(parts: RequestParts): RequestInit {
  const init: RequestInit = {
    method: parts.method,
    headers: requestHeaders(parts),
    credentials: parts.credentials,
    cache: "no-store",
    signal: parts.signal,
  };
  if (parts.body !== undefined) init.body = JSON.stringify(parts.body);
  return init;
}
