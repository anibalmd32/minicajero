/** Vida de un código de vínculo, igual que en el servidor (ADR-0013). */
export const LINK_CODE_TTL_MS = 10 * 60 * 1000;
/** Segundos antes del vencimiento en que se pide un código nuevo. */
export const RENEW_BEFORE_SECONDS = 30;

/**
 * Vencimiento con el reloj de este equipo: desde que llegó el código. No usa `expires_at` del servidor para que un
 * reloj local adelantado o atrasado no deje la cuenta atrás en cero y pida códigos sin parar.
 */
export function localExpiry(receivedAt: number): number {
  return receivedAt + LINK_CODE_TTL_MS;
}

/** Segundos que le quedan al código (nunca negativos). */
export function remainingSeconds(expiresAt: number, now: number): number {
  return Math.max(0, Math.floor((expiresAt - now) / 1000));
}

/** Cuenta atrás `9:05`. */
export function formatCountdown(seconds: number): string {
  const minutes = Math.floor(seconds / 60);
  return `${minutes}:${String(seconds % 60).padStart(2, "0")}`;
}

/** Indica si toca renovar el código. */
export function shouldRenew(seconds: number): boolean {
  return seconds <= RENEW_BEFORE_SECONDS;
}
