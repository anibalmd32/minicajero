import { usdToBsCents } from "../money-convert";
import type { PaymentCurrency, PaymentPreview } from "./payment-preview";

/** Factura pendiente a la que puede ir un abono global. */
export type PendingTarget = { id: string; number: number; balance_usd_cents: number };

/** Parte del abono que recibe una factura y si queda pagada. */
export type FifoPart = { id: string; number: number; usd_cents: number; bs_cents: number; settles: boolean };

function giveRestToLast(parts: FifoPart[], receivedBs: number): void {
  const last = parts.at(-1);
  if (!last) return;
  const allocated = parts.slice(0, -1).reduce((sum, part) => sum + part.bs_cents, 0);
  const rest = receivedBs - allocated;
  if (rest > 0) last.bs_cents = rest;
}

/**
 * Reparto de un abono global igual que `allocate_fifo` del servidor: la factura más antigua primero, cada una
 * hasta su saldo. Los Bs de cada parte salen de la tasa; si se recibió en Bs, la última se queda con el resto
 * para que la suma sea exactamente lo recibido.
 */
export function allocateFifo(
  pending: readonly PendingTarget[],
  preview: Pick<PaymentPreview, "usd_cents" | "bs_cents">,
  currency: PaymentCurrency,
  rate: number,
): FifoPart[] {
  const parts: FifoPart[] = [];
  let remaining = preview.usd_cents;
  for (const invoice of pending) {
    if (remaining <= 0) break;
    const usd = Math.min(remaining, invoice.balance_usd_cents);
    if (usd <= 0) continue;
    const settles = usd === invoice.balance_usd_cents;
    parts.push({ id: invoice.id, number: invoice.number, usd_cents: usd, bs_cents: usdToBsCents(usd, rate), settles });
    remaining -= usd;
  }
  if (currency === "VES") giveRestToLast(parts, preview.bs_cents);
  return parts;
}
