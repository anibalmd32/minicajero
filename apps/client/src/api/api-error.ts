import type { ApiErrorBody } from "./generated/ApiErrorBody";
/** Errores de validación por campo: campo → mensaje. */
export type FieldErrors = Record<string, string>;

/** Estado de un fallo de red: no hubo respuesta del servidor. */
export const NETWORK_FAILURE_STATUS = 0;

/**
 * Error de una llamada a la API. `status` 0 indica que no hubo conexión con el servidor. `retryAfterSeconds` viene
 * de la cabecera `Retry-After`.
 */
export class ApiError extends Error {
  constructor(
    public readonly status: number,
    message: string,
    public readonly details: FieldErrors = {},
    public readonly retryAfterSeconds: number | null = null,
  ) {
    super(message);
    this.name = "ApiError";
  }

  /** Indica si el servidor devolvió errores por campo. */
  get hasFieldErrors(): boolean {
    return Object.keys(this.details).length > 0;
  }
}

const UNREACHABLE_MESSAGE = "No hay conexión con MiniCajero";
const UNKNOWN_MESSAGE = "Algo salió mal. Inténtalo de nuevo";

const STATUS_MESSAGES: Record<number, string> = {
  400: "Revisa los datos e inténtalo de nuevo",
  401: "Inicia sesión para continuar",
  403: "No tienes permiso para hacer esto",
  404: "No encontramos lo que buscas",
  409: "Los datos cambiaron. Recarga e inténtalo de nuevo",
  429: "Demasiados intentos. Espera un momento",
  500: "Algo falló en el servidor. Inténtalo de nuevo",
  502: UNREACHABLE_MESSAGE,
  503: UNREACHABLE_MESSAGE,
  504: UNREACHABLE_MESSAGE,
};

const UNREACHABLE_STATUSES = new Set([NETWORK_FAILURE_STATUS, 502, 503, 504]);

function isStringRecord(value: unknown): value is Record<string, string> {
  return (
    typeof value === "object" && value !== null && Object.values(value).every((entry) => typeof entry === "string")
  );
}

/** Comprueba que un JSON recibido tiene la forma de error de la API `{ error, details? }`. */
export function isApiErrorBody(value: unknown): value is ApiErrorBody {
  if (typeof value !== "object" || value === null) return false;
  const body = value as { error?: unknown; details?: unknown };
  return typeof body.error === "string" && (body.details === undefined || isStringRecord(body.details));
}

function seconds(retryAfter: string | null): number | null {
  const value = Number(retryAfter);
  return retryAfter !== null && retryAfter.trim() !== "" && Number.isFinite(value) && value >= 0 ? value : null;
}

/** Convierte una respuesta fallida en `ApiError`, con el mensaje del servidor si lo trae. */
export function toApiError(status: number, body: unknown, retryAfter: string | null = null): ApiError {
  const wait = seconds(retryAfter);
  const fallback = STATUS_MESSAGES[status] ?? UNKNOWN_MESSAGE;
  if (!isApiErrorBody(body) || body.error === "") return new ApiError(status, fallback, {}, wait);
  return new ApiError(status, body.error, body.details ?? {}, wait);
}

/** Error de red: el servidor no respondió. */
export function networkError(): ApiError {
  return new ApiError(NETWORK_FAILURE_STATUS, UNREACHABLE_MESSAGE);
}

/** Indica si el error significa que el servidor no está al alcance: sin red, 502, 503 o 504. */
export function isServerUnreachable(error: unknown): boolean {
  return error instanceof ApiError && UNREACHABLE_STATUSES.has(error.status);
}

/**
 * Indica si no se sabe qué pasó con la petición: el servidor no respondió, o respondió 409 con `Retry-After`
 * porque la petición original con la misma `Idempotency-Key` sigue en curso.
 */
export function isOutcomeUnknown(error: unknown): boolean {
  if (isServerUnreachable(error)) return true;
  return error instanceof ApiError && error.status === 409 && error.retryAfterSeconds !== null;
}

/** Mensaje para mostrar de cualquier error. */
export function errorMessage(error: unknown): string {
  return error instanceof ApiError ? error.message : UNKNOWN_MESSAGE;
}
