import { describe, expect, test } from "bun:test";
import { realtimeUrl } from "./socket-url";

describe("realtimeUrl", () => {
  test("en web usa el mismo origen", () => {
    expect(realtimeUrl("", "http://localhost:4321", 12)).toBe("ws://localhost:4321/api/v1/realtime?since=12");
    expect(realtimeUrl("", "https://app.minicajero.test", null)).toBe("wss://app.minicajero.test/api/v1/realtime");
  });

  test("en Tauri usa la URL de la API", () => {
    expect(realtimeUrl("https://api.minicajero.test", "http://tauri.localhost", 3)).toBe(
      "wss://api.minicajero.test/api/v1/realtime?since=3",
    );
  });
});
