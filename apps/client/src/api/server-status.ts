type StatusListener = (reachable: boolean) => void;

const listeners = new Set<StatusListener>();
let reachable = true;

/** Indica si la última respuesta llegó del servidor. */
export function isServerReachable(): boolean {
  return reachable;
}

/** Avisa a los suscriptores si cambia el alcance del servidor. */
export function reportServerStatus(next: boolean): void {
  if (next === reachable) return;
  reachable = next;
  for (const listener of listeners) listener(next);
}

/** Se suscribe a los cambios de alcance del servidor. Devuelve la función para cancelar. */
export function onServerStatus(listener: StatusListener): () => void {
  listeners.add(listener);
  return () => listeners.delete(listener);
}

/** Resuelve cuando el servidor vuelve a estar al alcance. */
export function waitForServer(): Promise<void> {
  if (reachable) return Promise.resolve();
  return new Promise((resolve) => {
    const cancel = onServerStatus((now) => {
      if (!now) return;
      cancel();
      resolve();
    });
  });
}
