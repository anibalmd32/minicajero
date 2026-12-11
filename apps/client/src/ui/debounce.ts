/** Función que se ejecuta tras una pausa; `flush` la ejecuta ya y `cancel` la descarta. */
export type Debounced = { (): void; flush: () => void; cancel: () => void };

/** Ejecuta `run` cuando pasan `waitMs` sin nuevas llamadas. */
export function debounce(run: () => void, waitMs: number): Debounced {
  let timer: ReturnType<typeof setTimeout> | undefined;
  const cancel = () => {
    if (timer !== undefined) clearTimeout(timer);
    timer = undefined;
  };
  const flush = () => {
    cancel();
    run();
  };
  const debounced = () => {
    cancel();
    timer = setTimeout(flush, waitMs);
  };
  return Object.assign(debounced, { flush, cancel });
}
