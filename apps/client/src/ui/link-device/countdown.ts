/** Vida de un código de vínculo, igual que en el servidor (ADR-0013). */
export const LINK_CODE_TTL_MS = 10 * 60 * 1000;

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

/**
 * Indica si toca renovar el código: solo cuando ya venció. Pedir uno nuevo anula el anterior en el servidor, así
 * que renovarlo antes dejaría sin efecto el código que otro dispositivo acaba de escanear.
 */
export function shouldRenew(seconds: number): boolean {
  return seconds <= 0;
}

/** Momento, con el reloj del servidor, en que se creó un código a partir de su vencimiento. */
export function issuedAt(expiresAt: string): number {
  return Date.parse(expiresAt) - LINK_CODE_TTL_MS;
}

/**
 * Indica si un `device.linked` es de un dispositivo que entró con un código pedido desde que se abrió el modal.
 * Descarta a quien entró con contraseña o activó una cuenta, y los eventos viejos que se reenvían al reconectar.
 */
export function wasLinkedWithCode(
  origin: string | undefined,
  createdAt: string,
  firstCodeIssuedAt: number | null,
): boolean {
  if (origin !== "link" || firstCodeIssuedAt === null) return false;
  const created = Date.parse(createdAt);
  return Number.isNaN(created) || Number.isNaN(firstCodeIssuedAt) || created >= firstCodeIssuedAt;
}
