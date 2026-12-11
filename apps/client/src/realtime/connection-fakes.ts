import { createEventBus } from "./bus";
import type { ConnectionDeps, SocketLike } from "./connection-types";
import { type CursorStorage, createCursor } from "./cursor";
import type { LiveState } from "./live-status";

type Listener = (event: { data?: unknown; code?: number }) => void;
type Timers = Map<number, { run: () => void; ms: number }>;

/** WebSocket falso que registra lo enviado y deja disparar eventos. */
export class FakeSocket implements SocketLike {
  sent: string[] = [];
  closedWith: number | undefined;
  /** Como un navegador con la red caída: `close()` no dispara el evento `close` hasta mucho después. */
  hangsOnClose = false;
  private listeners = new Map<string, Listener[]>();

  constructor(readonly url: string) {}

  send(data: string): void {
    this.sent.push(data);
  }

  close(code?: number): void {
    this.closedWith = code;
    if (!this.hangsOnClose) this.emit("close", { code: code ?? 1000 });
  }

  addEventListener(type: string, listener: Listener): void {
    this.listeners.set(type, [...(this.listeners.get(type) ?? []), listener]);
  }

  emit(type: string, event: { data?: unknown; code?: number } = {}): void {
    for (const listener of this.listeners.get(type) ?? []) listener(event);
  }

  receive(message: object): void {
    this.emit("message", { data: JSON.stringify(message) });
  }
}

function fakeClock(timers: Timers): Pick<ConnectionDeps, "setTimer" | "clearTimer"> {
  let nextId = 1;
  return {
    setTimer: (run, ms) => {
      timers.set(nextId, { run, ms });
      return nextId++;
    },
    clearTimer: (id) => timers.delete(id),
  };
}

/** Almacén en memoria con la forma de `sessionStorage` y `localStorage`. */
export function memoryStorage(initial: Record<string, string> = {}): CursorStorage & { data: Record<string, string> } {
  const data = { ...initial };
  return {
    data,
    getItem: (key) => data[key] ?? null,
    setItem: (key, value) => {
      data[key] = value;
    },
  };
}

function fakeDelays(delays: number[]): Pick<ConnectionDeps, "nextDelay" | "resetDelay"> {
  let delay = 0;
  return {
    nextDelay: () => {
      delays.push(++delay);
      return delay;
    },
    resetDelay: () => {
      delay = 0;
    },
  };
}

function newHarness() {
  const timers: Timers = new Map();
  return {
    sockets: [] as FakeSocket[],
    states: [] as LiveState[],
    timers,
    revoked: 0,
    doubts: 0,
    delays: [] as number[],
    visible: true,
  };
}

/**
 * Dependencias falsas con reloj manual. `nextDelay` devuelve 1, 2, 3… y vuelve a 1 al conectar. `tab` es el cursor
 * que la pestaña ya traía; sin él, la pestaña es nueva.
 */
export function fakeDeps(token: string | null = null, tab: Record<string, string> = {}) {
  const harness = newHarness();
  const { timers } = harness;
  const deps: ConnectionDeps = {
    createSocket: (url) => {
      const socket = new FakeSocket(url);
      harness.sockets.push(socket);
      return socket;
    },
    url: (since) => (since === null ? "ws://x/rt" : `ws://x/rt?since=${since}`),
    helloToken: async () => token,
    cursor: createCursor(memoryStorage(tab), memoryStorage(), "b1"),
    bus: createEventBus(),
    setState: (state) => harness.states.push(state),
    onRevoked: () => harness.revoked++,
    onSessionDoubt: () => harness.doubts++,
    ...fakeDelays(harness.delays),
    ...fakeClock(timers),
    idleTimeoutMs: 60_000,
    connectTimeoutMs: 8_000,
    isVisible: () => harness.visible,
  };
  return { deps, harness };
}

/** Ejecuta el temporizador pendiente con esa espera. */
export function runTimer(timers: Timers, ms: number): void {
  const entry = [...timers.entries()].find(([, timer]) => timer.ms === ms);
  if (!entry) throw new Error(`No hay temporizador de ${ms} ms`);
  timers.delete(entry[0]);
  entry[1].run();
}
