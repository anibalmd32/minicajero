/** Respuesta JSON de la API con su estado HTTP. */
export interface ApiResult {
  status: number;
  body: unknown;
}

/** Cliente mínimo de la API de MiniCajero con un token `Bearer`. */
export class ProbeApi {
  constructor(
    readonly baseUrl: string,
    private readonly token?: string,
  ) {}

  /** La misma API con otro token. */
  withToken(token: string): ProbeApi {
    return new ProbeApi(this.baseUrl, token);
  }

  async request(method: string, path: string, body?: unknown): Promise<ApiResult> {
    const headers: Record<string, string> = {};
    if (this.token) headers.Authorization = `Bearer ${this.token}`;
    if (body !== undefined) headers["Content-Type"] = "application/json";
    const init: RequestInit = { method, headers };
    if (body !== undefined) init.body = JSON.stringify(body);
    const response = await fetch(`${this.baseUrl}/api/v1${path}`, init);
    const text = await response.text();
    return { status: response.status, body: text ? JSON.parse(text) : null };
  }

  /** URL del WebSocket de tiempo real. */
  realtimeUrl(): string {
    return `${this.baseUrl.replace(/^http/, "ws")}/api/v1/realtime`;
  }
}

/** Lee una propiedad de texto anidada de un JSON desconocido. */
export function textAt(value: unknown, ...path: string[]): string {
  let current: unknown = value;
  for (const key of path) {
    current = typeof current === "object" && current !== null ? (current as Record<string, unknown>)[key] : undefined;
  }
  if (typeof current !== "string") throw new Error(`Falta ${path.join(".")} en ${JSON.stringify(value)}`);
  return current;
}

/** Imprime el estado de un paso y falla si no es el esperado. */
export function expectStatus(step: string, result: ApiResult, status: number): void {
  console.log(`${step}: ${result.status}`);
  if (result.status !== status) throw new Error(`${step} respondió ${result.status}: ${JSON.stringify(result.body)}`);
}
