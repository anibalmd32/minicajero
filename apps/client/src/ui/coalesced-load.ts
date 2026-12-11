/** Recarga que junta los avisos: `request` nunca lanza dos cargas a la vez ni una por aviso. */
export type CoalescedLoad = { request: () => Promise<void>; now: () => Promise<void> };

type Timers = { set: (run: () => void, ms: number) => unknown };

const browserTimers: Timers = {
  set: (run, ms) => window.setTimeout(run, ms),
};

/** Carga sin solaparse: si se pide durante una carga, hace una sola más al terminar. */
function serialLoad(load: () => Promise<void>): () => Promise<void> {
  let running: Promise<void> | null = null;
  let again = false;
  const run = async (): Promise<void> => {
    if (running) {
      again = true;
      return running;
    }
    running = load().catch(() => undefined);
    await running;
    running = null;
    if (!again) return;
    again = false;
    await run();
  };
  return run;
}

/**
 * Junta las recargas pedidas por eventos. Con `waitMs`, carga ese tiempo después del primer aviso: la ráfaga que llega
 * mientras tanto cuesta una sola carga y un flujo continuo no la aplaza sin fin. Un aviso durante una carga provoca una sola carga más al terminar: la respuesta en curso puede ser
 * anterior al evento. `now` carga ya, sin esperar.
 */
export function createCoalescedLoad(
  load: () => Promise<void>,
  waitMs = 0,
  timers: Timers = browserTimers,
): CoalescedLoad {
  const run = serialLoad(load);
  let timer: unknown = null;
  let waiters: (() => void)[] = [];
  const fire = () => {
    timer = null;
    const done = waiters;
    waiters = [];
    void run().then(() => {
      for (const resolve of done) resolve();
    });
  };
  const request = () =>
    new Promise<void>((resolve) => {
      waiters.push(resolve);
      if (timer === null) timer = timers.set(fire, waitMs);
    });
  return { request, now: run };
}
