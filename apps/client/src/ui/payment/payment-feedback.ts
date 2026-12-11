import { ApiError } from "../../api/api-error";
import { getExchangeRate } from "../../api/exchange-rate";
import type { CustomerPaymentResult } from "../../api/payments";
import { moneyText } from "../money";
import { usdToBsCents } from "../money-convert";
import { currentRate, displayCurrency, setCurrentRate } from "../money-preferences";

function amountWithBoth(usdCents: number, bsCents: number): string {
  const text = moneyText(usdCents, bsCents, displayCurrency());
  return `${text.primary} ${text.secondary}`;
}

function invoiceList(result: CustomerPaymentResult, settled: boolean): string {
  return result.payments
    .filter((payment) => payment.invoice_settled === settled)
    .map((payment) => `#${payment.invoice_number}`)
    .join(", ");
}

/** Aviso tras un abono global: monto, facturas pagadas y parciales y cómo queda el saldo, como 1.x. */
export function customerPaymentSummary(result: CustomerPaymentResult, rate: number | null = currentRate()): string {
  const parts = [`Abono de ${amountWithBoth(result.amount_usd_cents, result.amount_bs_cents)} registrado.`];
  const settled = invoiceList(result, true);
  const partial = invoiceList(result, false);
  if (settled)
    parts.push(`${settled.includes(",") ? "Quedaron pagadas las facturas" : "Quedó pagada la factura"} ${settled}.`);
  if (partial) parts.push(`Abono parcial a la factura ${partial}.`);
  const balance = result.customer.balance_usd_cents;
  const bs = rate === null ? Number.NaN : usdToBsCents(balance, rate);
  parts.push(balance > 0 ? `Saldo pendiente: ${amountWithBoth(balance, bs)}.` : "El cliente quedó al día.");
  return parts.join(" ");
}

/** Si el servidor rechazó el abono porque cambió la tasa, la vuelve a leer y repinta el formulario. */
export async function refreshRateAfterConflict(error: unknown, refresh: () => void): Promise<void> {
  if (!(error instanceof ApiError) || error.status !== 409 || !error.details.rate) return;
  const overview = await getExchangeRate().catch(() => null);
  if (overview) setCurrentRate(overview.rate);
  refresh();
}
