import type { ImportSummary } from "../../api/business-data";
import { formatInteger } from "../../ui/number-input";

const LINES: { key: keyof ImportSummary; one: string; other: string }[] = [
  { key: "customers", one: "cliente", other: "clientes" },
  { key: "products", one: "producto", other: "productos" },
  { key: "invoices", one: "factura", other: "facturas" },
  { key: "invoice_items", one: "línea de factura", other: "líneas de factura" },
  { key: "payments", one: "abono", other: "abonos" },
  { key: "stock_movements", one: "movimiento de stock", other: "movimientos de stock" },
];

/** Resumen de la importación en líneas: «12 clientes», «1 factura». */
export function importSummaryLines(summary: ImportSummary): string[] {
  return LINES.map(({ key, one, other }) => `${formatInteger(summary[key])} ${summary[key] === 1 ? one : other}`);
}

/** Texto del avance: la subida en porcentaje y luego la espera mientras el servidor guarda. */
export function importProgressText(fraction: number): string {
  if (fraction >= 1) return "Archivo subido. Guardando los datos…";
  return `Subiendo el archivo: ${Math.floor(fraction * 100)} %`;
}
