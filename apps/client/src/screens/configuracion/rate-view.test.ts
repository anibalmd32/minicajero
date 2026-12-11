import { describe, expect, test } from "bun:test";
import type { ExchangeRateOverview } from "../../api/exchange-rate";
import { isLargeRateChange, largeChangeQuestion, manualRateProblem, overviewMeta, rateText } from "./rate-view";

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

describe("tasa manual: errores que cambian todos los montos", () => {
  test("1.050 no se acepta: puede ser mil cincuenta o uno con cinco", () => {
    expect(manualRateProblem("1.050")).toContain("Usa coma para los decimales");
    expect(manualRateProblem("12.345.678")).toContain("Usa coma para los decimales");
    expect(manualRateProblem("1.050,25")).toBeNull();
    expect(manualRateProblem("1,05")).toBeNull();
    expect(manualRateProblem("236.45")).toBeNull();
  });

  test("una tasa que se aleja más del 50 % de la vigente pide confirmación", () => {
    expect(isLargeRateChange(1.05, 236.4575)).toBe(true);
    expect(isLargeRateChange(400, 236.4575)).toBe(true);
    expect(isLargeRateChange(250, 236.4575)).toBe(false);
    expect(isLargeRateChange(354.68, 236.4575)).toBe(false);
    expect(isLargeRateChange(100, null)).toBe(false);
  });

  test("la pregunta muestra la tasa nueva y la vigente", () => {
    expect(largeChangeQuestion(1.05, 236.4575)).toContain("Bs 1,05");
    expect(largeChangeQuestion(1.05, 236.4575)).toContain("Bs 236,4575");
  });
});
