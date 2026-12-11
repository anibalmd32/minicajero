import { describe, expect, test } from "bun:test";
import { createConnection } from "./connection";
import { fakeDeps, runTimer } from "./connection-fakes";

const event = (seq: number, id: string) => ({
  type: "event",
  seq,
  created_at: "2026-12-10T10:00:00Z",
  event: { type: "device.revoked", payload: { id } },
});

describe("createConnection: eventos", () => {
  test("entrega cada evento una vez y reconecta desde el último", async () => {
    const { deps, harness } = fakeDeps();
    const seen: string[] = [];
    deps.bus.on("device.revoked", (payload) => seen.push(payload.id));
    createConnection(deps).start();
    const first = harness.sockets[0];
    first?.receive({ type: "ready", seq: 10 });
    first?.receive(event(11, "a"));
    first?.receive(event(11, "a"));
    first?.emit("close", { code: 1006 });
    runTimer(harness.timers, 1);
    expect(harness.sockets[1]?.url).toBe("ws://x/rt?since=11");
    harness.sockets[1]?.receive(event(12, "b"));
    expect(seen).toEqual(["a", "b"]);
    expect(harness.states).toEqual(["connecting", "live", "reconnecting"]);
  });
});

describe("createConnection: protocolo", () => {
  test("envía hello con el token en Tauri y responde al latido", async () => {
    const { deps, harness } = fakeDeps("tok");
    createConnection(deps).start();
    const socket = harness.sockets[0];
    socket?.emit("open");
    await Promise.resolve();
    socket?.receive({ type: "ping" });
    expect(socket?.sent).toEqual(['{"type":"hello","token":"tok"}', '{"type":"pong"}']);
  });

  test("resync avanza el cursor y pide recargar", () => {
    const { deps, harness } = fakeDeps();
    let reloads = 0;
    deps.bus.onResync(() => reloads++);
    createConnection(deps).start();
    harness.sockets[0]?.receive({ type: "resync", seq: 90 });
    expect(reloads).toBe(1);
    expect(deps.cursor.current()).toBe(90);
  });
});

describe("createConnection: cierres", () => {
  test("la espera crece con cada fallo y vuelve al inicio al conectar", () => {
    const { deps, harness } = fakeDeps();
    createConnection(deps).start();
    harness.sockets[0]?.emit("close", { code: 1006 });
    runTimer(harness.timers, 1);
    harness.sockets[1]?.emit("close", { code: 1011 });
    runTimer(harness.timers, 2);
    harness.sockets[2]?.receive({ type: "ready", seq: 1 });
    harness.sockets[2]?.emit("close", { code: 1006 });
    expect(harness.delays).toEqual([1, 2, 1]);
  });
});

describe("createConnection: cierres sin reintento", () => {
  test("sesión revocada: avisa y no reintenta", () => {
    const { deps, harness } = fakeDeps();
    createConnection(deps).start();
    harness.sockets[0]?.emit("close", { code: 4001 });
    expect(harness.revoked).toBe(1);
    expect(harness.states.at(-1)).toBe("offline");
    expect([...harness.timers.values()].filter((timer) => timer.ms !== 60_000)).toHaveLength(0);
  });

  test("más de 3 conexiones: estado claro sin bucle, reintenta solo a pedido", () => {
    const { deps, harness } = fakeDeps();
    const connection = createConnection(deps);
    connection.start();
    harness.sockets[0]?.emit("close", { code: 4003 });
    expect(harness.states.at(-1)).toBe("too-many");
    expect(harness.sockets).toHaveLength(1);
    connection.retryNow();
    expect(harness.sockets).toHaveLength(2);
  });
});

describe("createConnection: red", () => {
  test("sin red cierra y al volver reconecta en el acto", () => {
    const { deps, harness } = fakeDeps();
    const connection = createConnection(deps);
    connection.start();
    harness.sockets[0]?.receive({ type: "ready", seq: 4 });
    connection.disconnect();
    expect(harness.states.at(-1)).toBe("reconnecting");
    connection.retryNow();
    expect(harness.sockets[1]?.url).toBe("ws://x/rt?since=4");
    expect([...harness.timers.values()].map((timer) => timer.ms)).toEqual([8_000]);
  });

  test("si el servidor calla, cierra y reconecta", () => {
    const { deps, harness } = fakeDeps();
    createConnection(deps).start();
    harness.sockets[0]?.emit("open");
    runTimer(harness.timers, 60_000);
    expect(harness.sockets[0]?.closedWith).toBe(1000);
    expect(harness.states.at(-1)).toBe("reconnecting");
  });
});
