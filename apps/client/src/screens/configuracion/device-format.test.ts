import { describe, expect, test } from "bun:test";
import { capacityLabel, isAtCapacity, lastSeenLabel, platformLabel } from "./device-format";

const NOW = new Date("2026-12-10T19:00:00Z");

describe("lastSeenLabel", () => {
  test("dice el último uso en palabras, con la hora de Venezuela", () => {
    expect(lastSeenLabel("2026-12-10T18:59:00Z", NOW)).toBe("Ahora");
    expect(lastSeenLabel("2026-12-10T18:48:00Z", NOW)).toBe("Hace 12 min");
    expect(lastSeenLabel("2026-12-10T13:05:00Z", NOW)).toStartWith("Hoy, 9:05");
    expect(lastSeenLabel("2026-12-10T00:00:00Z", NOW)).toStartWith("Ayer, 8:00");
    expect(lastSeenLabel("2026-12-03T00:00:00Z", NOW)).toBe("2 dic.");
  });

  test("el día cambia a medianoche de Venezuela, no a la del dispositivo", () => {
    const justAfterMidnight = new Date("2026-12-11T04:30:00Z");
    expect(lastSeenLabel("2026-12-11T03:00:00Z", justAfterMidnight)).toStartWith("Ayer, 11:00");
    expect(lastSeenLabel("2026-12-11T04:05:00Z", justAfterMidnight)).toBe("Hace 25 min");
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
