import { api } from "./api";
import { type DownloadedFile, downloadFile } from "./file-transfer";
import type { ImportSummary } from "./generated/ImportSummary";
import { type UploadProgress, uploadFile } from "./upload";

export type { ImportSummary } from "./generated/ImportSummary";

const EXPORT_TIMEOUT_MS = 5 * 60_000;
const IMPORT_TIMEOUT_MS = 15 * 60_000;

type Counted = { total: number };

/** Descarga todos los datos del negocio en un archivo JSON. */
export function exportBusinessData(): Promise<DownloadedFile> {
  return downloadFile("/export", "minicajero-datos.json", EXPORT_TIMEOUT_MS);
}

/** Importa un respaldo de MiniCajero 1.x. Solo el dueño y solo en un negocio vacío. */
export function importLegacyBackup(file: File, onProgress: UploadProgress): Promise<ImportSummary> {
  return uploadFile<ImportSummary>("/import/legacy", "file", file, onProgress, IMPORT_TIMEOUT_MS);
}

/** Indica si el negocio aún no tiene clientes, productos ni facturas (condición para importar). */
export async function businessIsEmpty(): Promise<boolean> {
  const [customers, products, invoices] = await Promise.all(
    ["/customers", "/products", "/invoices"].map((path) => api.get<Counted>(path, { limit: 1 })),
  );
  return [customers, products, invoices].every((page) => (page?.total ?? 0) === 0);
}
