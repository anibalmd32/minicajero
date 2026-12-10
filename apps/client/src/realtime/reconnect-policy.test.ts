import { describe, expect, test } from "bun:test";
import { createBackoff, MAX_DELAY_MS, reconnectDelay } from "./reconnect-policy";

describe("reconnectDelay", () => {
  test("crece al doble y se reparte entre la mitad y el total", () => {
    expect(reconnectDelay(0, 0)).toBe(500);
    expect(reconnectDelay(0, 0.999)).toBeLessThanOrEqual(1000);
    expect(reconnectDelay(3, 0)).toBe(4000);
    expect(reconnectDelay(3, 1)).toBe(8000);
  });

  test("nunca pasa de 30 s", () => {
    for (const attempt of [5, 6, 10, 50, 1000]) {
      expect(reconnectDelay(attempt, 0.9999)).toBeLessThanOrEqual(MAX_DELAY_MS);
      expect(reconnectDelay(attempt, 0)).toBe(MAX_DELAY_MS / 2);
    }
  });
});

describe("createBackoff", () => {
  test("reinicia tras conectar", () => {
    const backoff = createBackoff(() => 1);
    expect([backoff.next(), backoff.next(), backoff.next()]).toEqual([1000, 2000, 4000]);
    backoff.reset();
    expect(backoff.attempts).toBe(0);
    expect(backoff.next()).toBe(1000);
  });
});
