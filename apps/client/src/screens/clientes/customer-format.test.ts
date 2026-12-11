import { describe, expect, test } from "bun:test";
import { customerFullName, editableDocNumber, formatPhone, owes } from "./customer-format";

describe("formato de clientes", () => {
  test("nombre completo", () => {
    expect(customerFullName({ first_name: "María", last_name: "Pérez" })).toBe("María Pérez");
  });

  test("documento editable sin el tipo", () => {
    expect(editableDocNumber({ doc_type: "J", document: "J-01234567-8" })).toBe("01234567-8");
    expect(editableDocNumber({ doc_type: "V", document: "12345678" })).toBe("12345678");
  });

  test("teléfono venezolano con guion", () => {
    expect(formatPhone("04121234567")).toBe("0412-1234567");
    expect(formatPhone("+58 412 1234567")).toBe("+58 412 1234567");
    expect(formatPhone(null)).toBe("");
  });

  test("debe solo con saldo positivo", () => {
    expect(owes({ balance_usd_cents: 1 })).toBe(true);
    expect(owes({ balance_usd_cents: 0 })).toBe(false);
  });
});
