import { api, type RequestOptions } from "./api";
import type { InvoiceDetailBody } from "./generated/InvoiceDetailBody";
import type { InvoicePage } from "./generated/InvoicePage";
import type { InvoicePaymentResult } from "./generated/InvoicePaymentResult";
import type { VoidedInvoiceBody } from "./generated/VoidedInvoiceBody";
import type { QueryParams } from "./query";

export type { InvoiceChangedPayload } from "./generated/InvoiceChangedPayload";
export type { InvoiceDetailBody } from "./generated/InvoiceDetailBody";
export type { InvoiceItemBody } from "./generated/InvoiceItemBody";
export type { InvoicePage } from "./generated/InvoicePage";
export type { InvoicePaymentResult } from "./generated/InvoicePaymentResult";
export type { InvoiceStatus } from "./generated/InvoiceStatus";
export type { InvoiceSummaryBody } from "./generated/InvoiceSummaryBody";
export type { InvoiceTotals } from "./generated/InvoiceTotals";
export type { PaymentType } from "./generated/PaymentType";
export type { VoidedInvoiceBody } from "./generated/VoidedInvoiceBody";

/** Abono a registrar. `amount` va tal cual se entendió para que el servidor explique los errores. */
export type PaymentInput = {
  amount: number | string | null;
  currency: "USD" | "VES";
  notes: string | null;
  expected_rate: number | null;
};

const invoicePath = (id: string) => `/invoices/${encodeURIComponent(id)}`;

/** Registra una venta. `idempotencyKey` es la del carrito: repetirla devuelve la misma factura. */
export function createInvoice(body: unknown, idempotencyKey: string): Promise<InvoiceDetailBody> {
  const options: RequestOptions = { idempotencyKey };
  return api.post<InvoiceDetailBody>("/invoices", body, options);
}

/** Busca facturas con filtros, paginación y los totales de todo el filtro. */
export function listInvoices(filters: QueryParams, limit: number, offset: number): Promise<InvoicePage> {
  return api.get<InvoicePage>("/invoices", { ...filters, limit, offset });
}

/** Una factura con sus líneas, abonos y cliente. */
export function getInvoice(id: string): Promise<InvoiceDetailBody> {
  return api.get<InvoiceDetailBody>(invoicePath(id));
}

/** Anula una factura con un motivo opcional: devuelve el stock y conserva los abonos. */
export function voidInvoice(id: string, reason: string): Promise<VoidedInvoiceBody> {
  return api.post<VoidedInvoiceBody>(`${invoicePath(id)}/void`, reason === "" ? {} : { reason });
}

/** Abona a una factura fiada. */
export function payInvoice(id: string, input: PaymentInput): Promise<InvoicePaymentResult> {
  return api.post<InvoicePaymentResult>(`${invoicePath(id)}/payments`, input);
}
