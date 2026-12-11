import { describe, expect, test } from "bun:test";
import { createConnection } from "./connection";
import { fakeDeps, runTimer } from "./connection-fakes";

function started() {
  const { deps, harness } = fakeDeps();
  const connection = createConnection(deps);
  connection.start();
  return { harness, connection };
}

describe("createConnection: volver a primer plano", () => {
  test("un intento que no llegó a abrir se abandona y se abre otro en el acto", () => {
    const { harness, connection } = started();
    harness.sockets[0]?.receive({ type: "ready", seq: 3 });
    harness.sockets[0]?.emit("close", { code: 1006 });
    runTimer(harness.timers, 1);
    const pending = harness.sockets[1];
    if (pending) pending.hangsOnClose = true;
    connection.wake();
    expect(pending?.closedWith).toBe(1000);
    expect(harness.sockets[2]?.url).toBe("ws://x/rt?since=3");
  });

  test("una conexión abierta se conserva", () => {
    const { harness, connection } = started();
    harness.sockets[0]?.emit("open");
    connection.wake();
    expect(harness.sockets).toHaveLength(1);
    expect(harness.sockets[0]?.closedWith).toBeUndefined();
  });
});

describe("createConnection: app oculta", () => {
  test("oculta no reintenta; al volver a primer plano conecta en el acto", () => {
    const { harness, connection } = started();
    harness.sockets[0]?.receive({ type: "ready", seq: 9 });
    harness.visible = false;
    harness.sockets[0]?.emit("close", { code: 1006 });
    runTimer(harness.timers, 1);
    expect(harness.sockets).toHaveLength(1);
    harness.visible = true;
    connection.wake();
    expect(harness.sockets[1]?.url).toBe("ws://x/rt?since=9");
  });
});

describe("createConnection: intento que no abre", () => {
  test("si el servidor no acepta en 8 s, lo abandona y reintenta", () => {
    const { harness } = started();
    const pending = harness.sockets[0];
    if (pending) pending.hangsOnClose = true;
    runTimer(harness.timers, 8_000);
    expect(pending?.closedWith).toBe(1000);
    expect(harness.states.at(-1)).toBe("reconnecting");
    runTimer(harness.timers, 1);
    expect(harness.sockets).toHaveLength(2);
  });
});
