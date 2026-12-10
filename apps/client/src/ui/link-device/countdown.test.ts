import { describe, expect, test } from "bun:test";
import { formatCountdown, issuedAt, localExpiry, remainingSeconds, shouldRenew, wasLinkedWithCode } from "./countdown";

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

  test("renueva solo cuando el código ya venció, para no anular uno recién escaneado", () => {
    expect(shouldRenew(30)).toBe(false);
    expect(shouldRenew(1)).toBe(false);
    expect(shouldRenew(0)).toBe(true);
  });
});

describe("wasLinkedWithCode", () => {
  const issued = issuedAt("2026-12-10T15:10:00Z");

  test("el código se creó 10 minutos antes de su vencimiento", () => {
    expect(issued).toBe(Date.parse("2026-12-10T15:00:00Z"));
  });

  test("acepta a quien se vinculó con un código pedido desde que se abrió el modal", () => {
    expect(wasLinkedWithCode("link", "2026-12-10T15:02:00Z", issued)).toBe(true);
  });

  test("ignora a quien entró con contraseña o activó una cuenta", () => {
    expect(wasLinkedWithCode("login", "2026-12-10T15:02:00Z", issued)).toBe(false);
    expect(wasLinkedWithCode("activation", "2026-12-10T15:02:00Z", issued)).toBe(false);
    expect(wasLinkedWithCode(undefined, "2026-12-10T15:02:00Z", issued)).toBe(false);
  });

  test("ignora un evento viejo reenviado al reconectar y todo antes del primer código", () => {
    expect(wasLinkedWithCode("link", "2026-12-10T09:00:00Z", issued)).toBe(false);
    expect(wasLinkedWithCode("link", "2026-12-10T15:02:00Z", null)).toBe(false);
  });
});
