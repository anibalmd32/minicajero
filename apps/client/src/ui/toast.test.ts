import { describe, expect, test } from "bun:test";
import { toastClasses, toastDuration } from "./toast";

describe("toastClasses", () => {
  test("usa el color semántico de cada tipo", () => {
    expect(toastClasses("success")).toContain("alert-success");
    expect(toastClasses("error")).toContain("alert-error");
    expect(toastClasses("warning")).toContain("alert-warning");
    expect(toastClasses("info")).toContain("alert-info");
  });
});

describe("toastDuration", () => {
  test("los errores se quedan más tiempo que las confirmaciones", () => {
    expect(toastDuration("error")).toBeGreaterThan(toastDuration("success"));
    expect(toastDuration("warning")).toBeGreaterThan(toastDuration("info"));
  });
});
