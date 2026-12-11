import { describe, expect, test } from "bun:test";
import type { ProductBody } from "../../api/generated/ProductBody";
import { addOutcome, notFoundOutcome, scanBlockedOutcome } from "./scan-outcome";

const harina = { id: "1", name: "Harina PAN", active: true } as ProductBody;

describe("scanBlockedOutcome", () => {
  test("un cobro sin confirmar bloquea el escaneo aunque no haya revisión abierta", () => {
    expect(scanBlockedOutcome(false, "check")?.status).toBe("no-target");
    expect(scanBlockedOutcome(false, "expired")?.message).toContain("cobro sin confirmar");
  });

  test("con la revisión del cobro abierta pide terminarla", () => {
    expect(scanBlockedOutcome(true, "none")?.message).toBe("Termina el cobro antes de escanear otro producto.");
  });

  test("sin cobro en curso deja escanear", () => {
    expect(scanBlockedOutcome(false, "none")).toBeNull();
  });
});

describe("addOutcome", () => {
  test("agregado dice cuántos hay en el carrito, como 1.x", () => {
    expect(addOutcome(harina, "added", 2)).toEqual({ status: "added", message: "Harina PAN · 2 en el carrito" });
  });

  test("sin stock y tope alcanzado avisan sin agregar", () => {
    expect(addOutcome(harina, "no_stock", 0)).toEqual({ status: "no-stock", message: "Sin stock: Harina PAN" });
    expect(addOutcome(harina, "max_reached", 3).message).toBe("Sin stock: Harina PAN · 3 en el carrito");
  });

  test("un producto desactivado no se vende", () => {
    expect(addOutcome({ ...harina, active: false }, "no_stock", 0).status).toBe("no-stock");
  });

  test("código desconocido usa el texto de 1.x", () => {
    expect(notFoundOutcome("7591234567890").message).toBe("No hay ningún producto con el código 7591234567890");
  });
});
