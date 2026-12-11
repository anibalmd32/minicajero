import { api } from "./api";
import { ApiError } from "./api-error";
import { type DownloadedFile, downloadFile } from "./file-transfer";
import type { ImportSummary } from "./generated/ImportSummary";
import { type UploadProgress, uploadFile } from "./upload";

export type { ImportSummary } from "./generated/ImportSummary";

const EXPORT_TIMEOUT_MS = 5 * 60_000;
const IMPORT_TIMEOUT_MS = 15 * 60_000;
const INCOMPLETE_EXPORT = "La descarga llegó incompleta. Inténtalo de nuevo en un minuto";

type Counted = { total: number };

/** Indica si el texto es un documento JSON completo. Una exportación cortada a medias no lo es. */
export function isCompleteJson(text: string): boolean {
  try {
    const parsed: unknown = JSON.parse(text);
    return typeof parsed === "object" && parsed !== null;
  } catch {
    return false;
  }
}

/**
 * Descarga todos los datos del negocio en un archivo JSON. Si el servidor corta el envío a medias, el archivo
 * llega incompleto aunque la descarga termine bien: se comprueba antes de darlo por bueno.
 */
export async function exportBusinessData(): Promise<DownloadedFile> {
  const file = await downloadFile("/export", "minicajero-datos.json", EXPORT_TIMEOUT_MS);
  if (!isCompleteJson(await file.blob.text())) throw new ApiError(0, INCOMPLETE_EXPORT);
  return file;
}

const importKeys = new Map<string, string>();

/** Clave de idempotencia de un archivo: la misma al reintentar el mismo archivo. */
export function importKeyFor(file: Pick<File, "name" | "size" | "lastModified">, newKey: () => string): string {
  const identity = `${file.name}|${file.size}|${file.lastModified}`;
  const key = importKeys.get(identity) ?? newKey();
  importKeys.set(identity, key);
  return key;
}

/**
 * Importa un respaldo de MiniCajero 1.x. Solo el dueño y solo en un negocio vacío. Reintentar el mismo archivo
 * lleva la misma clave: si el servidor ya lo importó y la respuesta se perdió, devuelve el mismo resumen.
 */
export function importLegacyBackup(file: File, onProgress: UploadProgress): Promise<ImportSummary> {
  const key = importKeyFor(file, () => crypto.randomUUID());
  return uploadFile<ImportSummary>("/import/legacy", { field: "file", file, key }, onProgress, IMPORT_TIMEOUT_MS);
}

/** Indica si el negocio aún no tiene clientes, productos ni facturas (condición para importar). */
export async function businessIsEmpty(): Promise<boolean> {
  const [customers, products, invoices] = await Promise.all(
    ["/customers", "/products", "/invoices"].map((path) => api.get<Counted>(path, { limit: 1 })),
  );
  return [customers, products, invoices].every((page) => (page?.total ?? 0) === 0);
}
