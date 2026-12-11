import { formatBs, formatUsd } from "../money-format";

/** Lo que se comparte de una factura: nada del cliente, solo el negocio, el número y los montos. */
export type InvoiceShare = {
  business: string;
  number: number;
  date: string;
  voided: boolean;
  totalUsdCents: number;
  totalBsCents: number;
  balanceUsdCents: number;
  balanceBsCents: number | null;
};

/** Lo que se comparte de un estado de cuenta: el negocio, el nombre del cliente y su saldo. */
export type StatementShare = {
  business: string;
  customer: string;
  date: string;
  balanceUsdCents: number;
  balanceBsCents: number | null;
  pendingInvoices: number;
};

function bothCurrencies(usdCents: number, bsCents: number): string {
  return `${formatUsd(usdCents)} (${formatBs(bsCents)})`;
}

function balanceText(usdCents: number, bsCents: number | null): string {
  const bs = bsCents === null ? "" : ` (${formatBs(bsCents)} a la tasa de hoy)`;
  return `${formatUsd(usdCents)}${bs}`;
}

function invoiceState(share: InvoiceShare): string {
  if (share.voided) return "Anulada";
  if (share.balanceUsdCents <= 0) return "Pagada";
  return `Saldo: ${balanceText(share.balanceUsdCents, share.balanceBsCents)}`;
}

/** Texto de una factura para WhatsApp u otra app: negocio, número y fecha, total en dos monedas y saldo. */
export function invoiceShareText(share: InvoiceShare): string {
  return [
    share.business,
    `Factura #${share.number} · ${share.date}`,
    `Total: ${bothCurrencies(share.totalUsdCents, share.totalBsCents)}`,
    invoiceState(share),
  ].join("\n");
}

function pendingLine(count: number): string {
  return count === 1 ? "1 factura pendiente" : `${count} facturas pendientes`;
}

/** Texto del estado de cuenta: negocio, cliente y fecha, saldo en dos monedas y facturas pendientes. */
export function statementShareText(share: StatementShare): string {
  const header = [share.business, `Estado de cuenta de ${share.customer} · ${share.date}`];
  if (share.balanceUsdCents <= 0) return [...header, "Al día: no tiene deuda pendiente."].join("\n");
  const balance = `Saldo pendiente: ${balanceText(share.balanceUsdCents, share.balanceBsCents)}`;
  return [...header, balance, pendingLine(share.pendingInvoices)].join("\n");
}
