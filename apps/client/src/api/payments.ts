import { api } from "./api";
import type { CustomerPaymentResult } from "./generated/CustomerPaymentResult";
import type { CustomerStatement } from "./generated/CustomerStatement";
import type { PaymentInput } from "./invoices";

export type { AppliedPayment } from "./generated/AppliedPayment";
export type { CustomerPaymentResult } from "./generated/CustomerPaymentResult";
export type { CustomerStatement } from "./generated/CustomerStatement";
export type { PaymentBody } from "./generated/PaymentBody";
export type { PaymentChangedPayload } from "./generated/PaymentChangedPayload";
export type { PendingInvoiceBody } from "./generated/PendingInvoiceBody";
export type { StatementEntry } from "./generated/StatementEntry";

const customerPath = (id: string) => `/customers/${encodeURIComponent(id)}`;

/** Estado de cuenta del cliente. */
export function getStatement(customerId: string): Promise<CustomerStatement> {
  return api.get<CustomerStatement>(`${customerPath(customerId)}/statement`);
}

/** Abono global del cliente: se reparte a las facturas más antiguas primero. */
export function payCustomer(customerId: string, input: PaymentInput): Promise<CustomerPaymentResult> {
  return api.post<CustomerPaymentResult>(`${customerPath(customerId)}/payments`, input);
}

/** Revierte un abono registrado por error. */
export function deletePayment(paymentId: string): Promise<unknown> {
  return api.delete<unknown>(`/payments/${encodeURIComponent(paymentId)}`);
}
