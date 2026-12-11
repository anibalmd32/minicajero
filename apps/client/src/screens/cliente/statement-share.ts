import type { CustomerStatement } from "../../api/payments";
import { currentSession } from "../../ui/current-session";
import { formatDate } from "../../ui/date-format";
import { usdToBsCents } from "../../ui/money-convert";
import { currentRate } from "../../ui/money-preferences";
import { statementShareText } from "../../ui/share/share-text";
import { customerFullName } from "../clientes/customer-format";

/** Texto para compartir el estado de cuenta con el propio cliente: su nombre, su saldo y sus facturas pendientes. */
export async function statementShareMessage(statement: CustomerStatement): Promise<string> {
  const session = await currentSession();
  const rate = currentRate();
  const balance = statement.summary.balance_usd_cents;
  return statementShareText({
    business: session?.business.name ?? "MiniCajero",
    customer: customerFullName(statement.customer),
    date: formatDate(new Date(statement.generated_at)),
    balanceUsdCents: balance,
    balanceBsCents: rate === null ? null : usdToBsCents(balance, rate),
    pendingInvoices: statement.summary.pending_invoices,
  });
}
