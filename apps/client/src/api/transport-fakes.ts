import { DEFAULT_RETRY_POLICY } from "./retry-policy";
import type { TransportConfig } from "./transport";

/** Petición que recibió el `fetch` falso. */
export type Recorded = { url: string; init: RequestInit };

/** Respuesta JSON de la API para las pruebas. */
export function jsonResponse(status: number, body: unknown, headers: Record<string, string> = {}): Response {
  return new Response(JSON.stringify(body), {
    status,
    headers: { "content-type": "application/json", ...headers },
  });
}

/** Transporte sin red: responde en orden con `responses` (un `Error` simula un fallo de red) y anota lo enviado. */
export function fakeConfig(responses: Array<Response | Error>, overrides: Partial<TransportConfig> = {}) {
  const calls: Recorded[] = [];
  const sleeps: number[] = [];
  const timeouts: number[] = [];
  let keys = 0;
  const config: TransportConfig = {
    fetch: async (url, init) => {
      calls.push({ url, init });
      const next = responses.shift();
      if (next === undefined || next instanceof Error) throw next ?? new Error("sin respuesta");
      return next;
    },
    baseUrl: "",
    credentials: "include",
    token: async () => null,
    newKey: () => `clave-${++keys}`,
    sleep: async (ms) => {
      sleeps.push(ms);
    },
    retry: DEFAULT_RETRY_POLICY,
    timeoutMs: 20_000,
    abortAfter: (ms) => {
      timeouts.push(ms);
      return new AbortController().signal;
    },
    ...overrides,
  };
  return { config, calls, sleeps, timeouts };
}

/** Cabecera de una petición anotada. */
export function header(call: Recorded | undefined, name: string): string | null {
  return new Headers(call?.init.headers).get(name);
}
