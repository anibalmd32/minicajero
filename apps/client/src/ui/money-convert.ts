const RATE_DECIMALS = 4;
const RATE_SCALE = 10n ** BigInt(RATE_DECIMALS);
const PERCENT_DECIMALS = 2;
const PERCENT_SCALE = 100n * 10n ** BigInt(PERCENT_DECIMALS);

/** Multiplica por 10^places sobre la representación decimal, sin ruido binario: `shiftDecimalPoint(1.005, 2)` = 100,5. */
export function shiftDecimalPoint(value: number, places: number): number {
  const [mantissa = "0", exponent = "0"] = String(value).split("e");
  return Number(`${mantissa}e${Number(exponent) + places}`);
}

function scaled(value: number, places: number): bigint | null {
  if (!Number.isFinite(value) || value < 0) return null;
  const result = Math.round(shiftDecimalPoint(value, places));
  return Number.isSafeInteger(result) ? BigInt(result) : null;
}

function positiveRate(rate: number): bigint | null {
  const result = scaled(rate, RATE_DECIMALS);
  return result !== null && result > 0n ? result : null;
}

function divideRoundingHalfAwayFromZero(numerator: bigint, divisor: bigint): bigint {
  const negative = numerator < 0n;
  const absolute = negative ? -numerator : numerator;
  const quotient = (absolute * 2n + divisor) / (divisor * 2n);
  return negative ? -quotient : quotient;
}

function safeNumber(value: bigint): number {
  const result = Number(value);
  return Number.isSafeInteger(result) ? result : Number.NaN;
}

/**
 * Céntimos Bs de un monto en centavos USD a una tasa con hasta 4 decimales. Cálculo exacto con enteros, igual
 * que el servidor: `Math.round(30 * 32.05)` da 961 y el valor correcto es 962. `NaN` si algún dato no es válido.
 */
export function usdToBsCents(usdCents: number, rate: number): number {
  const scaledRate = positiveRate(rate);
  if (scaledRate === null || !Number.isSafeInteger(usdCents)) return Number.NaN;
  return safeNumber(divideRoundingHalfAwayFromZero(BigInt(usdCents) * scaledRate, RATE_SCALE));
}

/** Centavos USD de un monto en céntimos Bs, con la misma regla que el servidor. `NaN` si algún dato no es válido. */
export function bsToUsdCents(bsCents: number, rate: number): number {
  const scaledRate = positiveRate(rate);
  if (scaledRate === null || !Number.isSafeInteger(bsCents)) return Number.NaN;
  return safeNumber(divideRoundingHalfAwayFromZero(BigInt(bsCents) * RATE_SCALE, scaledRate));
}

/** `percent` % de un monto entero, redondeado como el servidor: 16 % de 1005 = 160,8 → 161. `NaN` si no es válido. */
export function percentOf(cents: number, percent: number): number {
  const scaledPercent = scaled(percent, PERCENT_DECIMALS);
  if (scaledPercent === null || !Number.isSafeInteger(cents)) return Number.NaN;
  return safeNumber(divideRoundingHalfAwayFromZero(BigInt(cents) * scaledPercent, PERCENT_SCALE));
}

/** Monto decimal escrito a centavos enteros sin error de coma flotante: 10,005 → 1001. `NaN` si no es válido. */
export function toCents(amount: number): number {
  if (!Number.isFinite(amount)) return Number.NaN;
  const cents = Math.round(shiftDecimalPoint(Math.abs(amount), 2));
  if (!Number.isSafeInteger(cents)) return Number.NaN;
  return (amount < 0 ? -cents : cents) || 0;
}
