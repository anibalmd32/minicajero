import { describe, expect, test } from "bun:test";
import { filenameFrom } from "./file-transfer";

describe("nombre del archivo descargado", () => {
  test("lo toma de Content-Disposition", () => {
    expect(filenameFrom('attachment; filename="minicajero-2026-12-11.json"', "x.json")).toBe(
      "minicajero-2026-12-11.json",
    );
    expect(filenameFrom("attachment; filename=datos.json", "x.json")).toBe("datos.json");
  });

  test("usa el nombre por defecto si no viene", () => {
    expect(filenameFrom(null, "x.json")).toBe("x.json");
    expect(filenameFrom("attachment", "x.json")).toBe("x.json");
  });
});
