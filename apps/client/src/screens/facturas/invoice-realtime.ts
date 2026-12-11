import { onEvent, onResync } from "../../realtime/bus";
import type { InvoiceList } from "./invoice-list";
import { type InvoiceLiveAction, invoiceChangeAction, paymentChangeAction } from "./invoice-live";

function apply(list: InvoiceList, action: InvoiceLiveAction): void {
  if (action.patch) list.patch(action.patch);
  if (action.reload) void list.reload();
}

/**
 * Mantiene el listado al día: una anulación o un abono cambian la fila visible al momento; la recarga en silencio
 * (que junta los avisos seguidos) pone los totales y las facturas nuevas.
 */
export function bindInvoiceRealtime(list: InvoiceList): void {
  onEvent("invoice.created", (payload) => apply(list, invoiceChangeAction(payload, list.visibleIds())));
  onEvent("invoice.voided", (payload) => apply(list, invoiceChangeAction(payload, list.visibleIds())));
  onEvent("payment.created", (payload) => apply(list, paymentChangeAction(payload, list.visibleIds())));
  onEvent("payment.deleted", (payload) => apply(list, paymentChangeAction(payload, list.visibleIds())));
  onEvent("customer.changed", () => void list.reload());
  onEvent("data.imported", () => void list.reload());
  onResync(() => void list.reload());
}
