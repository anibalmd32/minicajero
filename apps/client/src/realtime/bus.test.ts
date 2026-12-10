import { describe, expect, test } from "bun:test";
import { createEventBus } from "./bus";

describe("createEventBus", () => {
  test("entrega cada evento solo a los suscritos a su tipo", () => {
    const bus = createEventBus();
    const linked: string[] = [];
    const revoked: string[] = [];
    bus.on("device.linked", (payload, meta) => linked.push(`${payload.name}@${meta.seq}`));
    const cancel = bus.on("device.revoked", (payload) => revoked.push(payload.id));
    bus.emit(
      { type: "device.linked", payload: { id: "d2", name: "Teléfono", platform: "android", origin: "link" } },
      { seq: 3, createdAt: "" },
    );
    bus.emit({ type: "device.revoked", payload: { id: "d2" } }, { seq: 4, createdAt: "" });
    cancel();
    bus.emit({ type: "device.revoked", payload: { id: "d3" } }, { seq: 5, createdAt: "" });
    expect(linked).toEqual(["Teléfono@3"]);
    expect(revoked).toEqual(["d2"]);
  });

  test("avisa de resync", () => {
    const bus = createEventBus();
    let count = 0;
    const cancel = bus.onResync(() => count++);
    bus.emitResync();
    cancel();
    bus.emitResync();
    expect(count).toBe(1);
  });
});
