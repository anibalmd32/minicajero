const RATE_DECIMALS = 4;
const RATE_SCALE = 10n ** BigInt(RATE_DECIMALS);

function shiftDecimalPoint(value: number, places: number): number {
  const [mantissa = "0", exponent = "0"] = String(value).split("e");
  return Number(`${mantissa}e${Number(exponent) + places}`);
}

function scaledRate(rate: number): bigint | null {
  if (!Number.isFinite(rate) || rate <= 0) return null;
  const scaled = Math.round(shiftDecimalPoint(rate, RATE_DECIMALS));
  return scaled > 0 && Number.isSafeInteger(scaled) ? BigInt(scaled) : null;
}

function divideRoundingHalfAwayFromZero(numerator: bigint, divisor: bigint): bigint {
  const negative = numerator < 0n;
  const absolute = negative ? -numerator : numerator;
  const quotient = (absolute * 2n + divisor) / (divisor * 2n);
  return negative ? -quotient : quotient;
}

/**
 * Céntimos Bs de un monto en centavos USD a una tasa con hasta 4 decimales. Cálculo exacto con enteros, igual
 * que el servidor: `Math.round(30 * 32.05)` da 961 y el valor correcto es 962. `NaN` si algún dato no es válido.
 */
export function usdToBsCents(usdCents: number, rate: number): number {
  const scaled = scaledRate(rate);
  if (scaled === null || !Number.isSafeInteger(usdCents)) return Number.NaN;
  const bsCents = Number(divideRoundingHalfAwayFromZero(BigInt(usdCents) * scaled, RATE_SCALE));
  return Number.isSafeInteger(bsCents) ? bsCents : Number.NaN;
}
