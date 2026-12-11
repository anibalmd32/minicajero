import type { DisplayCurrency } from "../../ui/money";
import { moneyText } from "../../ui/money";
import { toCents } from "../../ui/money-convert";
import { isAmbiguousThousands, parseDecimalInput } from "../../ui/number-input";
import { type CartTotals, computeChange, type ReceivedCurrency } from "./cart";

/** Texto del vuelto y su tono: `short` si lo recibido no alcanza. */
export type ChangeView = { text: string; tone: "ok" | "short" | "error" | "none" };

const EXAMPLE = "Escribe un monto, por ejemplo 20 o 20,50.";

function amountText(usdCents: number, bsCents: number, currency: DisplayCurrency): string {
  const text = moneyText(usdCents, bsCents, currency);
  return `${text.primary} ${text.secondary}`;
}

/** Monto recibido en centavos, o el motivo por el que no se entiende. */
export function receivedCents(text: string): number | string | null {
  if (text.trim() === "") return null;
  if (isAmbiguousThousands(text)) return "¿Mil o con decimales? Escribe 1050 o 1,05.";
  const parsed = parseDecimalInput(text);
  if (parsed === null || Number.isNaN(parsed) || parsed < 0) return EXAMPLE;
  const cents = toCents(parsed);
  return Number.isNaN(cents) ? EXAMPLE : cents;
}

/** Vuelto (o lo que falta) al recibir `text` en `currency` por una venta de contado con esos totales. */
export function describeChange(
  text: string,
  currency: ReceivedCurrency,
  totals: CartTotals,
  rate: number | null,
): ChangeView {
  const received = receivedCents(text);
  if (received === null) return { text: "", tone: "none" };
  if (typeof received === "string") return { text: received, tone: "error" };
  if (rate === null || totals.total_bs_cents === null) return { text: "", tone: "none" };
  const change = computeChange(totals.total_usd_cents, totals.total_bs_cents, received, currency, rate);
  const difference = currency === "VES" ? change.bs_cents : change.usd_cents;
  const display: DisplayCurrency = currency === "VES" ? "VES" : "USD";
  const amount = amountText(Math.abs(change.usd_cents), Math.abs(change.bs_cents), display);
  if (difference === 0) return { text: "Pago exacto: no hay vuelto.", tone: "ok" };
  return difference < 0 ? { text: `Faltan ${amount}`, tone: "short" } : { text: `Vuelto: ${amount}`, tone: "ok" };
}
