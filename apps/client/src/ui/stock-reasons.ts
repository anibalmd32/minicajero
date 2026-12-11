import type { StockReason } from "../api/generated/StockReason";

/** Datos de un movimiento que hacen falta para describir su motivo. */
export type MovementReason = { reason: StockReason; note: string | null; invoice_number?: number | null };

const REASON_LABELS: Record<StockReason, string> = {
  sale: "Venta",
  void: "Anulación",
  adjustment: "Ajuste",
  initial: "Stock inicial",
  import: "Importado de 1.x",
};

/** Motivos en el orden del filtro. */
export const STOCK_REASONS: readonly StockReason[] = ["sale", "void", "adjustment", "initial", "import"];

/** Nombre corto del motivo: «Venta», «Ajuste». */
export function reasonLabel(reason: StockReason): string {
  return REASON_LABELS[reason];
}

/** Motivo en lenguaje claro: «Venta · Factura 128», «Ajuste: conteo físico», «Stock inicial». */
export function describeReason(movement: MovementReason): string {
  const label = REASON_LABELS[movement.reason];
  const invoice = movement.invoice_number ?? null;
  if ((movement.reason === "sale" || movement.reason === "void") && invoice !== null) {
    return `${label} · Factura ${invoice}`;
  }
  const note = movement.note?.trim() ?? "";
  return note === "" ? label : `${label}: ${note}`;
}

const quantityFormat = new Intl.NumberFormat("es-VE");

/** Cantidad con signo: `+5` o `−3`. */
export function signedQuantity(delta: number): string {
  const amount = quantityFormat.format(Math.abs(delta));
  return delta > 0 ? `+${amount}` : `−${amount}`;
}
