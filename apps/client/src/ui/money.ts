import type { DisplayCurrency } from "../api/generated/DisplayCurrency";
import { usdToBsCents } from "./money-convert";
import { formatBs, formatUsd } from "./money-format";

export type { DisplayCurrency } from "../api/generated/DisplayCurrency";

/** Textos de un monto en las dos monedas: el principal y el secundario ya entre paréntesis. */
export type MoneyText = { primary: string; secondary: string };

/** Céntimos Bs de un monto: los guardados (snapshot de factura) o los calculados con la tasa vigente. */
export function bsCentsOf(usdCents: number, rate: number | null, snapshotBsCents?: number): number {
  if (snapshotBsCents !== undefined) return snapshotBsCents;
  return rate === null ? Number.NaN : usdToBsCents(usdCents, rate);
}

/** Textos del monto según la moneda principal: `$ 10,00` y `(Bs 8.888,91)` o al revés. */
export function moneyText(usdCents: number, bsCents: number, currency: DisplayCurrency): MoneyText {
  const usd = formatUsd(usdCents);
  const bs = formatBs(bsCents);
  return currency === "USD" ? { primary: usd, secondary: `(${bs})` } : { primary: bs, secondary: `(${usd})` };
}

/** Tasa con 2 a 4 decimales en formato `es-VE`: `36,1235`. */
export function formatRate(rate: number): string {
  return new Intl.NumberFormat("es-VE", { minimumFractionDigits: 2, maximumFractionDigits: 4 }).format(rate);
}
