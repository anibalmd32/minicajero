import type { InvoiceDetailBody } from "../../api/invoices";
import type { PaymentBody } from "../../api/payments";
import { formatDateTime } from "../../ui/date-format";
import { formatRate } from "../../ui/money";
import { formatInteger, unitsLabel } from "../../ui/number-input";

/** Unidades vendidas en la factura. */
export function totalUnits(invoice: Pick<InvoiceDetailBody, "items">): number {
  return invoice.items.reduce((sum, item) => sum + item.quantity, 0);
}

/** Lo que devuelve al inventario la anulación. */
export function voidStockText(invoice: Pick<InvoiceDetailBody, "items">): string {
  const products = invoice.items.length === 1 ? "1 producto" : `${formatInteger(invoice.items.length)} productos`;
  return `Se devolverán al inventario ${unitsLabel(totalUnits(invoice))} (${products}).`;
}

function sentence(text: string): string {
  const trimmed = text.trim();
  return /[.!?]$/.test(trimmed) ? trimmed : `${trimmed}.`;
}

/** Aviso de factura anulada con fecha y motivo, como 1.x. */
export function voidNoticeText(invoice: Pick<InvoiceDetailBody, "voided_at" | "void_reason">): string {
  const when = invoice.voided_at ? ` el ${formatDateTime(new Date(invoice.voided_at))}` : "";
  const reason = invoice.void_reason ? ` Motivo: ${sentence(invoice.void_reason)}` : " Sin motivo indicado.";
  return `${sentence(`Factura anulada${when}`)}${reason} Las unidades vendidas volvieron al inventario y no suma en los totales.`;
}

/** Detalle de un abono: moneda y tasa. */
export function paymentDetail(payment: Pick<PaymentBody, "currency" | "rate">): string {
  return `En ${payment.currency === "VES" ? "bolívares" : "dólares"} · Tasa Bs ${formatRate(payment.rate)}`;
}

/** La factura admite abonos: fiada y con saldo. */
export function canPay(invoice: Pick<InvoiceDetailBody, "payment_type" | "status" | "balance_usd_cents">): boolean {
  return invoice.payment_type === "credit" && invoice.status === "pending" && invoice.balance_usd_cents > 0;
}
