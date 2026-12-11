import type { CustomerStatement, StatementEntry } from "../../api/payments";
import { formatRate } from "../../ui/money";
import { formatInteger } from "../../ui/number-input";

/** Moneda de un abono en palabras. */
export function currencyLabel(currency: StatementEntry["currency"]): string {
  return currency === "VES" ? "bolívares" : "dólares";
}

/** Línea de detalle de un movimiento, como 1.x. */
export function entryDetail(entry: StatementEntry): string {
  if (entry.kind === "payment")
    return `Recibido en ${currencyLabel(entry.currency)} · Tasa Bs ${formatRate(entry.rate)}`;
  if (entry.invoice_status === "void") return "Anulada: no suma al saldo";
  return entry.payment_type === "cash" ? "Contado: pagada al vender" : "Fiado";
}

/** Texto de las facturas pendientes del resumen. */
export function pendingCountText(summary: CustomerStatement["summary"], formatDay: (iso: string) => string): string {
  if (summary.pending_invoices === 0) return "Ninguna";
  const since = summary.oldest_pending_at ? ` desde el ${formatDay(summary.oldest_pending_at)}` : "";
  return `${formatInteger(summary.pending_invoices)}${since}`;
}

/** `1 movimiento` o `12 movimientos`. */
export function entriesCountText(count: number): string {
  return `${formatInteger(count)} ${count === 1 ? "movimiento" : "movimientos"}`;
}

/** Un abono se puede revertir si cuenta (su factura no está anulada). */
export function canRevert(entry: StatementEntry): boolean {
  return entry.kind === "payment" && entry.payment_id !== null && entry.counts;
}
