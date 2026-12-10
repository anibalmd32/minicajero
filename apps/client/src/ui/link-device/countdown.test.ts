import { describe, expect, test } from "bun:test";
import { formatCountdown, localExpiry, remainingSeconds, shouldRenew } from "./countdown";

describe("countdown", () => {
  const received = Date.parse("2026-12-10T15:00:00Z");
  const expires = localExpiry(received);

  test("vence a los 10 minutos de llegar, con el reloj local", () => {
    expect(remainingSeconds(expires, received + 1000)).toBe(599);
    expect(remainingSeconds(expires, received + 11 * 60 * 1000)).toBe(0);
  });

  test("muestra minutos y segundos", () => {
    expect(formatCountdown(599)).toBe("9:59");
    expect(formatCountdown(65)).toBe("1:05");
    expect(formatCountdown(0)).toBe("0:00");
  });

  test("renueva en los últimos 30 segundos", () => {
    expect(shouldRenew(31)).toBe(false);
    expect(shouldRenew(30)).toBe(true);
  });
});
