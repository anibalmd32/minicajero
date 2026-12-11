import { formatRate } from "../../ui/money";
import { usdToBsCents } from "../../ui/money-convert";
import { formatBs, formatUsd } from "../../ui/money-format";
import { countDecimals, isAmbiguousThousands, parseDecimalInput } from "../../ui/number-input";

/** Precio máximo de un producto en USD, igual que el servidor. */
export const PRICE_MAX_USD = 1_000_000;

/** Pista cuando el precio usa puntos que pueden ser miles o decimales. */
export const PRICE_DECIMALS_HINT =
  "Usa coma para los decimales: escribe 1.050,00 para mil cincuenta o 1,05 para uno con cinco.";

/** Texto bajo el precio y si señala un problema. */
export type PricePreview = { text: string; problem: boolean };

/** Problema del precio escrito, o `null` si se puede enviar. */
export function priceProblem(text: string): string | null {
  const price = parseDecimalInput(text);
  if (price === null) return null;
  if (isAmbiguousThousands(text)) return PRICE_DECIMALS_HINT;
  if (Number.isNaN(price) || price < 0) return "Escribe un monto válido, por ejemplo 12,50.";
  if (countDecimals(price) > 2) return "Usa como máximo 2 decimales, por ejemplo 12,55.";
  if (price > PRICE_MAX_USD) return `El precio máximo es ${formatUsd(PRICE_MAX_USD * 100)}.`;
  return null;
}

/** Vista previa del precio: el equivalente en bolívares con la tasa vigente, o el problema del texto. */
export function pricePreview(text: string, rate: number | null): PricePreview {
  const price = parseDecimalInput(text);
  if (price === null)
    return { text: "Se guarda en dólares; en bolívares se calcula con la tasa del día.", problem: false };
  const problem = priceProblem(text);
  if (problem !== null) return { text: problem, problem: true };
  const bsCents = rate === null ? Number.NaN : usdToBsCents(Math.round(price * 100), rate);
  if (Number.isNaN(bsCents))
    return { text: "Sin tasa del día: no se puede calcular el precio en bolívares.", problem: false };
  return { text: `Equivale a ${formatBs(bsCents)} (tasa ${formatRate(rate ?? 0)} Bs por $).`, problem: false };
}
