import { describe, expect, test } from "bun:test";
import { importKeyFor, isCompleteJson } from "../../api/business-data";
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

describe("descarga e importación", () => {
  test("una exportación cortada a medias no pasa por archivo completo", () => {
    expect(isCompleteJson('{"customers":[{"id":"1"}],"products":[]}')).toBe(true);
    expect(isCompleteJson('{"customers":[{"id":"1"}],"products":[{"id"')).toBe(false);
    expect(isCompleteJson("")).toBe(false);
    expect(isCompleteJson('"texto"')).toBe(false);
  });

  test("reintentar el mismo archivo lleva la misma clave y otro archivo, otra", () => {
    let created = 0;
    const newKey = () => `clave-${++created}`;
    const backup = { name: "respaldo.sqlite", size: 2048, lastModified: 1765400000000 };
    expect(importKeyFor(backup, newKey)).toBe("clave-1");
    expect(importKeyFor({ ...backup }, newKey)).toBe("clave-1");
    expect(importKeyFor({ ...backup, size: 4096 }, newKey)).toBe("clave-2");
  });
});
