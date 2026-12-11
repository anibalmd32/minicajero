import { describe, expect, test } from "bun:test";
import { createConnection } from "./connection";
import { fakeDeps, runTimer } from "./connection-fakes";

const OWN_CURSOR = { "mc.cursor.b1": "500" };
const event = (seq: number, id: string) => ({
  type: "event",
  seq,
  created_at: "2026-12-10T10:00:00Z",
  event: { type: "device.revoked", payload: { id } },
});

function started(tab: Record<string, string> = {}) {
  const { deps, harness } = fakeDeps(null, tab);
  const seen: string[] = [];
  let reloads = 0;
  deps.bus.on("device.revoked", (payload) => seen.push(payload.id));
  deps.bus.onResync(() => reloads++);
  const connection = createConnection(deps);
  connection.start();
  return { deps, harness, connection, seen, reloads: () => reloads };
}

describe("createConnection: datos cargados antes de conectar", () => {
  test("una pestaña nueva pide recargar al conectar, una sola vez", () => {
    const { harness, reloads } = started();
    harness.sockets[0]?.receive({ type: "ready", seq: 30 });
    expect(reloads()).toBe(1);
    harness.sockets[0]?.emit("close", { code: 1006 });
    runTimer(harness.timers, 1);
    harness.sockets[1]?.receive({ type: "ready", seq: 31 });
    expect(reloads()).toBe(1);
    expect(harness.sockets[1]?.url).toBe("ws://x/rt?since=30");
  });

  test("una pestaña con cursor propio sigue desde él y no recarga", () => {
    const { harness, reloads } = started(OWN_CURSOR);
    expect(harness.sockets[0]?.url).toBe("ws://x/rt?since=500");
    harness.sockets[0]?.receive({ type: "ready", seq: 502 });
    expect(reloads()).toBe(0);
  });
});

describe("createConnection: cursor por delante del servidor", () => {
  test("resync baja el cursor y los eventos siguientes se entregan", () => {
    const { deps, harness, seen, reloads } = started(OWN_CURSOR);
    const socket = harness.sockets[0];
    socket?.receive({ type: "ready", seq: 10 });
    socket?.receive({ type: "resync", seq: 10 });
    socket?.receive(event(11, "a"));
    socket?.receive(event(12, "b"));
    expect(seen).toEqual(["a", "b"]);
    expect(reloads()).toBe(1);
    expect(deps.cursor.current()).toBe(12);
  });
});

describe("createConnection: sesión en duda", () => {
  test("un cierre 4002 pide comprobar la sesión y reintenta", () => {
    const { harness } = started();
    harness.sockets[0]?.emit("close", { code: 4002 });
    expect(harness.doubts).toBe(1);
    expect(harness.revoked).toBe(0);
    expect(harness.states.at(-1)).toBe("reconnecting");
    runTimer(harness.timers, 1);
    expect(harness.sockets).toHaveLength(2);
  });
});

describe("createConnection: conexión colgada", () => {
  test("sin red no espera al cierre del navegador: al volver abre otra en el acto", () => {
    const { harness, connection } = started();
    const hung = harness.sockets[0];
    if (hung) hung.hangsOnClose = true;
    hung?.receive({ type: "ready", seq: 4 });
    connection.disconnect();
    expect(harness.states.at(-1)).toBe("reconnecting");
    connection.retryNow();
    expect(harness.sockets[1]?.url).toBe("ws://x/rt?since=4");
    hung?.emit("close", { code: 1006 });
    hung?.receive(event(5, "tarde"));
    expect(harness.sockets).toHaveLength(2);
    expect([...harness.timers.values()].map((timer) => timer.ms)).toEqual([8_000]);
  });

  test("si el servidor calla y el cierre no llega, reconecta igual", () => {
    const { harness } = started();
    const hung = harness.sockets[0];
    if (hung) hung.hangsOnClose = true;
    hung?.emit("open");
    runTimer(harness.timers, 60_000);
    expect(hung?.closedWith).toBe(1000);
    expect(harness.states.at(-1)).toBe("reconnecting");
    runTimer(harness.timers, 1);
    expect(harness.sockets).toHaveLength(2);
  });
});

describe("createConnection: salir de la página y volver", () => {
  test("stop cierra la conexión sin reintentar y start reconecta desde el cursor", () => {
    const { harness, connection } = started();
    harness.sockets[0]?.receive({ type: "ready", seq: 7 });
    connection.stop();
    expect(harness.sockets[0]?.closedWith).toBe(1000);
    expect(harness.timers.size).toBe(0);
    connection.retryNow();
    expect(harness.sockets).toHaveLength(1);
    connection.start();
    expect(harness.sockets[1]?.url).toBe("ws://x/rt?since=7");
  });
});
