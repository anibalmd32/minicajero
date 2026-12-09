import { describe, expect, test } from "bun:test";
import { toastClasses } from "./toast";

describe("toastClasses", () => {
  test("usa el color semántico de cada tipo", () => {
    expect(toastClasses("success")).toContain("alert-success");
    expect(toastClasses("error")).toContain("alert-error");
    expect(toastClasses("info")).toContain("alert-info");
  });
});
