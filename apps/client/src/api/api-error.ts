import type { ApiErrorBody } from "./generated/ApiErrorBody";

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
