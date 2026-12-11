import type { InvoiceDetailBody } from "../../api/invoices";
import { currentSession } from "../../ui/current-session";
import { formatDate } from "../../ui/date-format";
import { usdToBsCents } from "../../ui/money-convert";
import { currentRate } from "../../ui/money-preferences";
import { invoiceShareText } from "../../ui/share/share-text";

/** Texto para compartir la factura: el saldo en bolívares va a la tasa de hoy, como en la pantalla. */
export async function invoiceShareMessage(invoice: InvoiceDetailBody): Promise<string> {
  const session = await currentSession();
  const rate = currentRate();
  return invoiceShareText({
    business: session?.business.name ?? "MiniCajero",
    number: invoice.number,
    date: formatDate(new Date(invoice.created_at)),
    voided: invoice.status === "void",
    totalUsdCents: invoice.total_usd_cents,
    totalBsCents: invoice.total_bs_cents,
    balanceUsdCents: invoice.status === "void" ? 0 : invoice.balance_usd_cents,
    balanceBsCents: rate === null ? null : usdToBsCents(invoice.balance_usd_cents, rate),
  });
}
