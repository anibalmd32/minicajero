import { describe, expect, test } from "bun:test";
import { capacityLabel, isAtCapacity, lastSeenLabel, platformLabel } from "./device-format";

const NOW = new Date(2026, 11, 10, 15, 0);

describe("lastSeenLabel", () => {
  test("dice el último uso en palabras", () => {
    expect(lastSeenLabel(new Date(2026, 11, 10, 14, 59).toISOString(), NOW)).toBe("Ahora");
    expect(lastSeenLabel(new Date(2026, 11, 10, 14, 48).toISOString(), NOW)).toBe("Hace 12 min");
    expect(lastSeenLabel(new Date(2026, 11, 10, 9, 5).toISOString(), NOW)).toStartWith("Hoy, 9:05");
    expect(lastSeenLabel(new Date(2026, 11, 9, 20, 0).toISOString(), NOW)).toBe("Ayer");
    expect(lastSeenLabel(new Date(2026, 11, 2, 20, 0).toISOString(), NOW)).toBe("2 dic.");
  });
});

describe("cupo y plataforma", () => {
  test("cuenta el cupo usado", () => {
    expect(capacityLabel(3, 5)).toBe("3 de 5");
    expect(isAtCapacity(4, 5)).toBe(false);
    expect(isAtCapacity(5, 5)).toBe(true);
  });

  test("nombra la plataforma", () => {
    expect(platformLabel("windows")).toBe("Windows");
    expect(platformLabel("web")).toBe("Navegador");
  });
});
