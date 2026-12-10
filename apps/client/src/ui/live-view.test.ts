import { describe, expect, test } from "bun:test";
import { describeLiveState } from "./live-view";

describe("describeLiveState", () => {
  test("en vivo en verde y los cortes en amarillo", () => {
    expect(describeLiveState("live")).toMatchObject({ tone: "success", label: "En vivo" });
    expect(describeLiveState("reconnecting").tone).toBe("warning");
    expect(describeLiveState("offline").label).toBe("Sin conexión");
  });

  test("con demasiadas ventanas explica qué hacer", () => {
    expect(describeLiveState("too-many").detail).toContain("Cierra una");
  });
});
