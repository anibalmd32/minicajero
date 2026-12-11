import { describe, expect, test } from "bun:test";
import { importProgressText, importSummaryLines } from "./import-view";

describe("importación de 1.x", () => {
  test("resume los conteos en singular y plural", () => {
    const lines = importSummaryLines({
      customers: 1,
      products: 1250,
      invoices: 3,
      invoice_items: 1,
      payments: 0,
      stock_movements: 2,
    });
    expect(lines).toEqual([
      "1 cliente",
      "1.250 productos",
      "3 facturas",
      "1 línea de factura",
      "0 abonos",
      "2 movimientos de stock",
    ]);
  });

  test("muestra el avance de la subida", () => {
    expect(importProgressText(0.456)).toBe("Subiendo el archivo: 45 %");
    expect(importProgressText(1)).toBe("Archivo subido. Guardando los datos…");
  });
});
