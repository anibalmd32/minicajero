import type { EventBus } from "./bus";
import type { EventCursor } from "./cursor";
import type { LiveState } from "./live-status";

/** Lo que la conexión usa de un `WebSocket`. */
export type SocketLike = {
  send: (data: string) => void;
  close: (code?: number) => void;
  addEventListener: (
    type: "open" | "message" | "close",
    listener: (event: { data?: unknown; code?: number }) => void,
  ) => void;
};

/** Dependencias de la conexión, inyectables para probarla sin red. */
export type ConnectionDeps = {
  createSocket: (url: string) => SocketLike;
  url: (since: number | null) => string;
  helloToken: () => Promise<string | null>;
  cursor: EventCursor;
  bus: EventBus;
  setState: (state: LiveState) => void;
  onRevoked: () => void;
  onSessionDoubt: () => void;
  nextDelay: () => number;
  resetDelay: () => void;
  setTimer: (run: () => void, ms: number) => number;
  clearTimer: (id: number) => void;
  idleTimeoutMs: number;
  /** Plazo para que el servidor acepte la conexión; un intento que no abre a tiempo se abandona y se reintenta. */
  connectTimeoutMs: number;
  /** Si la app está a la vista. Oculta no reintenta: los intentos en segundo plano se cuelgan y bloquean al siguiente. */
  isVisible: () => boolean;
};

/** Control de la conexión en vivo. */
export type Connection = {
  start: () => void;
  retryNow: () => void;
  /** Al volver la app a primer plano: abandona un intento que quedó colgado en segundo plano y reconecta ya. */
  wake: () => void;
  disconnect: () => void;
  stop: () => void;
};
