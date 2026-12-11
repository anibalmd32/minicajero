import type { InvoiceStatus } from "../../api/generated/InvoiceStatus";
import type { PayloadOf } from "../../realtime/bus";

/** Cambio inmediato de una fila visible: estado y saldo que trae el evento. */
export type RowPatch = { id: string; status: InvoiceStatus; balanceUsdCents: number };

/** Qué hace el listado ante un evento: corregir una fila al momento y recargar (los totales cambian). */
export type InvoiceLiveAction = { patch: RowPatch | null; reload: boolean };

type InvoiceEvent = PayloadOf<"invoice.created"> | PayloadOf<"invoice.voided">;
type PaymentEvent = PayloadOf<"payment.created"> | PayloadOf<"payment.deleted">;

/**
 * `invoice.voided`: la fila visible pasa a anulada en el acto, sin esperar la recarga. `invoice.created`: la
 * recarga en silencio la muestra si cumple los filtros. Siempre se recarga: cambian los totales del filtro.
 */
export function invoiceChangeAction(payload: InvoiceEvent, visible: ReadonlySet<string>): InvoiceLiveAction {
  const patch = visible.has(payload.id)
    ? { id: payload.id, status: payload.status, balanceUsdCents: payload.balance_usd_cents }
    : null;
  return { patch, reload: true };
}

/** Un abono o su reversión cambian el estado y el saldo de su factura. */
export function paymentChangeAction(payload: PaymentEvent, visible: ReadonlySet<string>): InvoiceLiveAction {
  const patch = visible.has(payload.invoice_id)
    ? { id: payload.invoice_id, status: payload.invoice_status, balanceUsdCents: payload.invoice_balance_usd_cents }
    : null;
  return { patch, reload: true };
}
