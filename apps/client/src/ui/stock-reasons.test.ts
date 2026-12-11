import { describe, expect, test } from "bun:test";
import { describeReason, reasonLabel, signedQuantity } from "./stock-reasons";

describe("motivos de stock", () => {
  test("ventas y anulaciones nombran la factura", () => {
    expect(describeReason({ reason: "sale", note: null, invoice_number: 128 })).toBe("Venta · Factura 128");
    expect(describeReason({ reason: "void", note: null, invoice_number: 120 })).toBe("Anulación · Factura 120");
  });

  test("los ajustes llevan su nota", () => {
    expect(describeReason({ reason: "adjustment", note: "conteo físico" })).toBe("Ajuste: conteo físico");
    expect(describeReason({ reason: "adjustment", note: "  " })).toBe("Ajuste");
    expect(describeReason({ reason: "initial", note: null })).toBe("Stock inicial");
  });

  test("sin número de factura queda el motivo solo", () => {
    expect(describeReason({ reason: "sale", note: null })).toBe("Venta");
    expect(reasonLabel("import")).toBe("Importado de 1.x");
  });

  test("cantidad con signo", () => {
    expect(signedQuantity(5)).toBe("+5");
    expect(signedQuantity(-1200)).toBe("−1.200");
  });
});
