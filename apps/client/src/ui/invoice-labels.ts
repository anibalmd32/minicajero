import type { InvoiceStatus } from "../api/generated/InvoiceStatus";
import type { PaymentType } from "../api/generated/PaymentType";

/** Estado de una factura en palabras. */
export const STATUS_LABELS: Record<InvoiceStatus, string> = { paid: "Pagada", pending: "Pendiente", void: "Anulada" };

/** Clases daisyUI del distintivo de cada estado. */
export const STATUS_BADGES: Record<InvoiceStatus, string> = {
  paid: "badge-success badge-soft",
  pending: "badge-warning badge-soft text-amber-text",
  void: "badge-ghost",
};

/** Condición de pago en palabras. */
export const PAYMENT_TYPE_LABELS: Record<PaymentType, string> = { cash: "Contado", credit: "Fiado" };

/** Pone texto y color al distintivo `[data-estado]` de una factura. */
export function fillStatusBadge(badge: HTMLElement, status: InvoiceStatus): void {
  badge.textContent = STATUS_LABELS[status];
  badge.className = `badge badge-sm whitespace-nowrap ${STATUS_BADGES[status]}`;
}
