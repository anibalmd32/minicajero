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
};

/** Control de la conexión en vivo. */
export type Connection = { start: () => void; retryNow: () => void; disconnect: () => void; stop: () => void };
