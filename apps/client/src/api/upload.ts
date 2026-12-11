import { deviceSession } from "../platform/device-session";
import { isTauri } from "../platform/runtime";
import { networkError, toApiError } from "./api-error";
import { apiUrl } from "./api-url";

/** Avance de la subida, de 0 a 1. */
export type UploadProgress = (fraction: number) => void;

function parsed(text: string, contentType: string | null): unknown {
  if (!(contentType ?? "").includes("application/json") || text === "") return text;
  try {
    return JSON.parse(text);
  } catch {
    return text;
  }
}

function settle<T>(xhr: XMLHttpRequest, resolve: (value: T) => void, reject: (error: unknown) => void): void {
  const body = parsed(xhr.responseText, xhr.getResponseHeader("content-type"));
  if (xhr.status === 0) reject(networkError());
  else if (xhr.status < 200 || xhr.status >= 300)
    reject(toApiError(xhr.status, body, xhr.getResponseHeader("retry-after")));
  else if (typeof body === "string") reject(networkError());
  else resolve(body as T);
}

/**
 * Sube un archivo en `multipart/form-data` (campo `field`) con avance. Un solo intento (`safeToRepeat: false`): el
 * servidor no repite una importación. `XMLHttpRequest` porque `fetch` no informa del avance de la subida.
 */
export async function uploadFile<T>(
  path: string,
  field: string,
  file: File,
  onProgress: UploadProgress,
  timeoutMs: number,
) {
  const token = await deviceSession.read();
  return new Promise<T>((resolve, reject) => {
    const xhr = new XMLHttpRequest();
    xhr.open("POST", apiUrl(path));
    xhr.timeout = timeoutMs;
    xhr.withCredentials = !isTauri();
    xhr.setRequestHeader("Accept", "application/json");
    xhr.setRequestHeader("Idempotency-Key", crypto.randomUUID());
    if (token !== null) xhr.setRequestHeader("Authorization", `Bearer ${token}`);
    xhr.upload.addEventListener(
      "progress",
      (event) => event.lengthComputable && onProgress(event.loaded / event.total),
    );
    xhr.addEventListener("load", () => settle(xhr, resolve, reject));
    for (const failure of ["error", "timeout", "abort"]) xhr.addEventListener(failure, () => reject(networkError()));
    const form = new FormData();
    form.append(field, file);
    xhr.send(form);
  });
}
