import { describe, expect, test } from "bun:test";
import type { ExchangeRateOverview } from "../../api/exchange-rate";
import { manualRateProblem, overviewMeta, rateText } from "./rate-view";

const overview = (partial: Partial<ExchangeRateOverview>): ExchangeRateOverview => ({
  status: {
    online: true,
    syncing: false,
    stale: false,
    last_attempt_at: null,
    last_success_at: null,
    last_error: null,
  },
  id: "r",
  rate: 236.4575,
  source: "api",
  mode: "auto",
  api_date: null,
  updated_at: null,
  ...partial,
});

describe("tasa en Configuración", () => {
  test("describe la tasa vigente", () => {
    expect(rateText(236.4575)).toBe("Bs 236,4575 por $");
    expect(rateText(null)).toBe("—");
    expect(overviewMeta(overview({}))).toBe("Modo automático · Origen: oficial");
    expect(overviewMeta(overview({ mode: "manual", source: "manual" }))).toBe("Modo manual · Origen: manual");
    expect(overviewMeta(overview({ rate: null }))).toBe("Aún no hay tasa registrada.");
  });

  test("valida la tasa manual", () => {
    expect(manualRateProblem("")).toBe("Escribe la tasa");
    expect(manualRateProblem("0")).toContain("mayor que 0");
    expect(manualRateProblem("36,12345")).toContain("4 decimales");
    expect(manualRateProblem("1.050,25")).toBeNull();
  });
});
