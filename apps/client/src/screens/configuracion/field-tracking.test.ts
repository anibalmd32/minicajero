import { describe, expect, test } from "bun:test";
import { editedFields } from "./field-tracking";

const shown = new Map([
  ["business_name", "Bodega La Esquina"],
  ["business_rif", "J-40123456-7"],
  ["business_phone", ""],
]);

describe("editedFields", () => {
  test("solo cuenta los campos cuyo texto ya no es el que llegó del servidor", () => {
    const current = new Map([...shown, ["business_phone", "0412-5551234"]]);
    expect([...editedFields(shown, (name) => current.get(name) ?? "")]).toEqual(["business_phone"]);
  });

  test("un campo sin tocar no cuenta aunque tenga el foco: no se guarda ni queda con un valor viejo", () => {
    expect(editedFields(shown, (name) => shown.get(name) ?? "").size).toBe(0);
  });

  test("antes de la primera carga no hay nada que guardar: un campo vacío no borra el dato del servidor", () => {
    expect(editedFields(new Map(), () => "").size).toBe(0);
  });
});
