/** Estado de la conexión en vivo. `too-many`: este dispositivo ya tiene 3 conexiones abiertas. */
export type LiveState = "connecting" | "live" | "reconnecting" | "offline" | "too-many";

type LiveListener = (state: LiveState) => void;

const listeners = new Set<LiveListener>();
let state: LiveState = "connecting";

/** Estado actual. */
export function liveState(): LiveState {
  return state;
}

/** Cambia el estado y avisa a los suscriptores. */
export function setLiveState(next: LiveState): void {
  if (next === state) return;
  state = next;
  for (const listener of listeners) listener(next);
}

/** Se suscribe a los cambios del estado en vivo. */
export function onLiveState(listener: LiveListener): () => void {
  listeners.add(listener);
  return () => listeners.delete(listener);
}
