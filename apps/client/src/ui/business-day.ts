const BUSINESS_UTC_OFFSET_MS = -4 * 60 * 60 * 1000;

/** Día del negocio (hora de Venezuela, UTC−4 fijo, como el servidor) de un instante: `2026-12-11`. */
export function businessDate(instant: Date): string {
  return new Date(instant.getTime() + BUSINESS_UTC_OFFSET_MS).toISOString().slice(0, 10);
}
