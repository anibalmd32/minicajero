/** Intentos y esperas de una petición ante fallos de conexión. */
export type RetryPolicy = {
  attempts: number;
  delayMs: (retry: number) => number;
};

const RETRY_DELAYS_MS = [400, 1200];

/** Tres intentos en total: el original y dos reintentos con espera creciente. */
export const DEFAULT_RETRY_POLICY: RetryPolicy = {
  attempts: RETRY_DELAYS_MS.length + 1,
  delayMs: (retry) => RETRY_DELAYS_MS[Math.min(retry, RETRY_DELAYS_MS.length) - 1] ?? 0,
};

/** Sin reintentos: un solo intento. */
export const NO_RETRY_POLICY: RetryPolicy = { attempts: 1, delayMs: () => 0 };
