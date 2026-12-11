import { deviceSession } from "../platform/device-session";
import { isTauri } from "../platform/runtime";
import { networkError, toApiError } from "./api-error";
import { apiUrl } from "./api-url";
import { readBody } from "./read-body";

/** Archivo descargado de la API con el nombre que propone el servidor. */
export type DownloadedFile = { blob: Blob; filename: string };

const FILENAME = /filename="?([^";]+)"?/i;

/** Nombre del archivo en `Content-Disposition`, o el indicado si no viene. */
export function filenameFrom(disposition: string | null, fallback: string): string {
  return FILENAME.exec(disposition ?? "")?.[1]?.trim() || fallback;
}

async function authHeaders(): Promise<Headers> {
  const headers = new Headers({ Accept: "application/json" });
  const token = await deviceSession.read();
  if (token !== null) headers.set("Authorization", `Bearer ${token}`);
  return headers;
}

/** Descarga un archivo de la API con la sesión del dispositivo. Lanza `ApiError` con el mensaje del servidor. */
export async function downloadFile(path: string, fallbackName: string, timeoutMs: number): Promise<DownloadedFile> {
  const init: RequestInit = {
    headers: await authHeaders(),
    credentials: isTauri() ? "omit" : "include",
    cache: "no-store",
    signal: AbortSignal.timeout(timeoutMs),
  };
  const response = await fetch(apiUrl(path), init).catch(() => {
    throw networkError();
  });
  if (!response.ok) throw toApiError(response.status, await readBody(response), response.headers.get("retry-after"));
  const blob = await response.blob().catch(() => {
    throw networkError();
  });
  return { blob, filename: filenameFrom(response.headers.get("content-disposition"), fallbackName) };
}
