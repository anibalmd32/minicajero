/** Espera mínima antes del primer reintento. */
export const BASE_DELAY_MS = 1000;
/** Espera máxima entre reintentos. */
export const MAX_DELAY_MS = 30_000;

/**
 * Espera antes del reintento número `attempt` (desde 0): crece al doble cada vez hasta 30 s y se reparte al azar
 * entre la mitad y el total, para que varios dispositivos no reconecten a la vez. `random` está en [0, 1).
 */
export function reconnectDelay(attempt: number, random: number): number {
  const ceiling = Math.min(MAX_DELAY_MS, BASE_DELAY_MS * 2 ** Math.max(0, attempt));
  return Math.round(ceiling / 2 + (ceiling / 2) * Math.min(Math.max(random, 0), 1));
}

/** Contador de intentos: crece con cada fallo y vuelve a 0 al conectar. */
export function createBackoff(random: () => number = Math.random) {
  let attempt = 0;
  return {
    next: () => reconnectDelay(attempt++, random()),
    reset: () => {
      attempt = 0;
    },
    get attempts() {
      return attempt;
    },
  };
}
