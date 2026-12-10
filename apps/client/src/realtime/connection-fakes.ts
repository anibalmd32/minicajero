import { createEventBus } from "./bus";
import type { ConnectionDeps, SocketLike } from "./connection-types";
import { createCursor } from "./cursor";
import type { LiveState } from "./live-status";

type Listener = (event: { data?: unknown; code?: number }) => void;
type Timers = Map<number, { run: () => void; ms: number }>;

/** WebSocket falso que registra lo enviado y deja disparar eventos. */
export class FakeSocket implements SocketLike {
  sent: string[] = [];
  closedWith: number | undefined;
  private listeners = new Map<string, Listener[]>();

  constructor(readonly url: string) {}

  send(data: string): void {
    this.sent.push(data);
  }

  close(code?: number): void {
    this.closedWith = code;
    this.emit("close", { code: code ?? 1000 });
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

function memoryCursor() {
  const storage = new Map<string, string>();
  return createCursor({ getItem: (key) => storage.get(key) ?? null, setItem: (k, v) => storage.set(k, v) }, "b1");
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

/** Dependencias falsas con reloj manual. `nextDelay` devuelve 1, 2, 3… y vuelve a 1 al conectar. */
export function fakeDeps(token: string | null = null) {
  const timers: Timers = new Map();
  const harness = {
    sockets: [] as FakeSocket[],
    states: [] as LiveState[],
    timers,
    revoked: 0,
    delays: [] as number[],
  };
  const deps: ConnectionDeps = {
    createSocket: (url) => {
      const socket = new FakeSocket(url);
      harness.sockets.push(socket);
      return socket;
    },
    url: (since) => (since === null ? "ws://x/rt" : `ws://x/rt?since=${since}`),
    helloToken: async () => token,
    cursor: memoryCursor(),
    bus: createEventBus(),
    setState: (state) => harness.states.push(state),
    onRevoked: () => harness.revoked++,
    ...fakeDelays(harness.delays),
    ...fakeClock(timers),
    idleTimeoutMs: 60_000,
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
