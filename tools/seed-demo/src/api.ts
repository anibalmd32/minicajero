/** Respuesta JSON de la API con su estado HTTP. */
export interface ApiResult {
  status: number;
  body: unknown;
}

/** Cliente mínimo de la API de MiniCajero 2 con un token `Bearer`. */
export class Api {
  constructor(
    readonly baseUrl: string,
    private readonly token = "",
  ) {}

  /** La misma API con otro token. */
  withToken(token: string): Api {
    return new Api(this.baseUrl, token);
  }

  async request(method: string, path: string, body?: unknown): Promise<ApiResult> {
    const headers: Record<string, string> = { "Idempotency-Key": crypto.randomUUID() };
    if (this.token) headers.Authorization = `Bearer ${this.token}`;
    if (body !== undefined) headers["Content-Type"] = "application/json";
    const init: RequestInit = { method, headers };
    if (body !== undefined) init.body = JSON.stringify(body);
    const response = await fetch(`${this.baseUrl}/api/v1${path}`, init);
    const text = await response.text();
    return { status: response.status, body: text ? JSON.parse(text) : null };
  }

  /** Petición que debe responder `status`; devuelve el cuerpo. */
  async expect(status: number, method: string, path: string, body?: unknown): Promise<unknown> {
    const result = await this.request(method, path, body);
    if (result.status !== status) {
      throw new Error(`${method} ${path} respondió ${result.status}: ${JSON.stringify(result.body)}`);
    }
    return result.body;
  }

  /** URL del WebSocket de tiempo real. */
  realtimeUrl(since?: number): string {
    const base = `${this.baseUrl.replace(/^http/, "ws")}/api/v1/realtime`;
    return since === undefined ? base : `${base}?since=${since}`;
  }
}

/** Valor anidado de un JSON desconocido. */
export function valueAt(value: unknown, ...path: string[]): unknown {
  let current: unknown = value;
  for (const key of path) {
    current = typeof current === "object" && current !== null ? (current as Record<string, unknown>)[key] : undefined;
  }
  return current;
}

/** Texto anidado de un JSON desconocido; falla si no existe. */
export function textAt(value: unknown, ...path: string[]): string {
  const found = valueAt(value, ...path);
  if (typeof found !== "string") throw new Error(`Falta ${path.join(".")} en ${JSON.stringify(value)}`);
  return found;
}

/** Número anidado de un JSON desconocido; falla si no existe. */
export function numberAt(value: unknown, ...path: string[]): number {
  const found = valueAt(value, ...path);
  if (typeof found !== "number") throw new Error(`Falta ${path.join(".")} en ${JSON.stringify(value)}`);
  return found;
}
