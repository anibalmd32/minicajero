const BUSINESS_UTC_OFFSET_MS = -4 * 60 * 60 * 1000;
const DAY_MS = 24 * 60 * 60 * 1000;

/** Día del negocio (hora de Venezuela, UTC−4 fijo, como el servidor) de un instante: `2026-12-11`. */
export function businessDate(instant: Date): string {
  return new Date(instant.getTime() + BUSINESS_UTC_OFFSET_MS).toISOString().slice(0, 10);
}

/**
 * Ejecuta `run` a la medianoche del negocio (hora de Venezuela) y en cada medianoche siguiente. Devuelve la función
 * que cancela el temporizador. Sirve para que las cifras de «hoy» cambien solas al terminar el día.
 */
export function scheduleAtBusinessMidnight(run: () => void): () => void {
  let timer: number;
  const schedule = () => {
    const local = Date.now() + BUSINESS_UTC_OFFSET_MS;
    const nextMidnight = Math.floor(local / DAY_MS) * DAY_MS + DAY_MS;
    timer = window.setTimeout(() => {
      run();
      schedule();
    }, nextMidnight - local);
  };
  schedule();
  return () => window.clearTimeout(timer);
}
