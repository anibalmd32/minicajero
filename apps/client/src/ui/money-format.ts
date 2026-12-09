/** Locale de formato de toda la app. */
export const LOCALE = "es-VE";

const amountFormat = new Intl.NumberFormat(LOCALE, {
  minimumFractionDigits: 2,
  maximumFractionDigits: 2,
  useGrouping: "always",
});

const EMPTY_VALUE = "—";

function formatCents(cents: number, symbol: string): string {
  if (!Number.isFinite(cents)) return EMPTY_VALUE;
  const sign = cents < 0 ? "-" : "";
  return `${sign}${symbol} ${amountFormat.format(Math.abs(cents) / 100)}`;
}

/** Centavos USD -> `$ 1.234,56`. */
export function formatUsd(cents: number): string {
  return formatCents(cents, "$");
}

/** Céntimos Bs -> `Bs 8.888,91`. */
export function formatBs(cents: number): string {
  return formatCents(cents, "Bs");
}

/** Céntimos Bs de un monto en centavos USD a una tasa dada, redondeado al céntimo. */
export function usdToBsCents(usdCents: number, rate: number): number {
  return Math.round(usdCents * rate);
}
