import { describe, expect, test } from "bun:test";
import { businessDate } from "./business-day";

describe("día del negocio", () => {
  test("las 23:30 del 28 en Caracas pertenecen al 28", () => {
    expect(businessDate(new Date("2026-12-29T03:30:00Z"))).toBe("2026-12-28");
    expect(businessDate(new Date("2026-12-29T04:00:00Z"))).toBe("2026-12-29");
  });
});
