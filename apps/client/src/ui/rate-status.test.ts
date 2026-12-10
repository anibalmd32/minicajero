import { describe, expect, test } from "bun:test";
import type { ExchangeRateOverview } from "../api/generated/ExchangeRateOverview";
import { describeRateStatus } from "./rate-status";

const NOW = new Date("2026-12-10T15:00:00Z");

function overview(changes: Partial<ExchangeRateOverview> = {}, status: Partial<ExchangeRateOverview["status"]> = {}) {
  const base: ExchangeRateOverview = {
    status: {
      online: true,
      syncing: false,
      stale: false,
      last_attempt_at: "2026-12-10T14:00:00Z",
      last_success_at: "2026-12-10T14:00:00Z",
      last_error: null,
    },
    id: "1",
    rate: 36.12,
    source: "api",
    mode: "auto",
    api_date: null,
    updated_at: "2026-12-10T14:00:00Z",
  };
  return { ...base, ...changes, status: { ...base.status, ...status } };
}

describe("describeRateStatus", () => {
  test("al día se ve en verde", () => {
    expect(describeRateStatus(overview(), true, NOW).tone).toBe("success");
  });

  test("sin conexión avisa en amarillo que la tasa podría no estar actualizada", () => {
    const offline = describeRateStatus(overview(), false, NOW);
    expect(offline.tone).toBe("warning");
    expect(offline.detail).toContain("la tasa podría no estar actualizada");
    expect(describeRateStatus(overview({}, { online: false }), true, NOW).label).toBe("Sin conexión");
  });

  test("tasa vieja, manual o ausente", () => {
    expect(describeRateStatus(overview({}, { stale: true }), true, NOW).label).toBe("Sin actualizar");
    expect(describeRateStatus(overview({ mode: "manual" }), false, NOW).label).toBe("Tasa manual");
    expect(describeRateStatus(overview({ rate: null }), true, NOW).tone).toBe("error");
    expect(describeRateStatus(overview({ rate: null }, { syncing: true }), true, NOW).tone).toBe("neutral");
  });
});

describe("describeRateStatus: texto", () => {
  test("no repite el punto tras «p. m.»", () => {
    expect(describeRateStatus(overview(), true, NOW).detail).not.toContain("..");
  });
});
