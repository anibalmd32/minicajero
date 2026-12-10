import { describe, expect, test } from "bun:test";
import { parseServerMessage } from "./messages";

describe("parseServerMessage", () => {
  test("acepta los mensajes del protocolo", () => {
    expect(parseServerMessage('{"type":"ready","seq":4}')).toEqual({ type: "ready", seq: 4 });
    expect(parseServerMessage('{"type":"ping"}')).toEqual({ type: "ping" });
    const event =
      '{"type":"event","seq":5,"created_at":"2026-12-10T10:00:00Z","event":{"type":"device.revoked","payload":{"id":"d1"}}}';
    expect(parseServerMessage(event)?.type).toBe("event");
  });

  test("rechaza lo que no sigue el protocolo", () => {
    for (const data of ["no json", '{"type":"ready"}', '{"type":"event","seq":1}', '{"type":"otro"}', "null", 3]) {
      expect(parseServerMessage(data)).toBeNull();
    }
  });
});
