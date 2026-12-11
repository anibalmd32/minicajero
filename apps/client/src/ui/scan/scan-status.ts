/** Resultado de aplicar un código escaneado en la pantalla. */
export const SCAN_STATUSES = [
  "added",
  "filled",
  "created",
  "found",
  "not-found",
  "no-stock",
  "no-target",
  "error",
] as const;

/** Resultado de un escaneo. */
export type ScanStatus = (typeof SCAN_STATUSES)[number];
