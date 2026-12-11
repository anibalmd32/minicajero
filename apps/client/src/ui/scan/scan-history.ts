import type { ScanStatus } from "./scan-status";

/** Tono visual de un resultado. */
export type ScanTone = "pending" | "success" | "warning" | "danger";

/** Tono del resultado de un escaneo. */
export function scanTone(status: ScanStatus): ScanTone {
  if (status === "added" || status === "filled" || status === "created" || status === "found") return "success";
  if (status === "error") return "danger";
  return "warning";
}

/** Escaneo en la lista de recientes. */
export interface ScanEntry {
  id: string;
  code: string;
  tone: ScanTone;
  message: string;
  at: number;
}

/** Cuántos escaneos recientes se muestran. */
export const MAX_RECENT_SCANS = 15;

/** Añade un escaneo al principio de la lista y descarta los más antiguos. */
export function pushScan(entries: readonly ScanEntry[], entry: ScanEntry, max = MAX_RECENT_SCANS): ScanEntry[] {
  return [entry, ...entries].slice(0, max);
}

/** Actualiza el resultado de un escaneo de la lista. Devuelve `null` si ya no está. */
export function resolveScan(
  entries: readonly ScanEntry[],
  id: string,
  tone: ScanTone,
  message: string,
): ScanEntry[] | null {
  if (!entries.some((entry) => entry.id === id)) return null;
  return entries.map((entry) => (entry.id === id ? { ...entry, tone, message } : entry));
}

/** Texto para los escaneos que quedaron sin respuesta al perderse la conexión: pueden haberse aplicado o no. */
export const LOST_SCAN_TEXT = "Se cortó la conexión. Revisa en la lista si se aplicó.";

/** Marca con un aviso los escaneos que seguían esperando respuesta: no se sabe si el servidor los aplicó. */
export function markPendingScansLost(entries: readonly ScanEntry[]): ScanEntry[] {
  return entries.map((entry) =>
    entry.tone === "pending" ? { ...entry, tone: "warning", message: LOST_SCAN_TEXT } : entry,
  );
}
