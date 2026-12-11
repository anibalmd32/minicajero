import { toCents } from "../money-convert";
import { isAmbiguousThousands, parseDecimalInput } from "../number-input";

/** Explicación de 1.x para un monto como `1.050`, que puede ser mil cincuenta o uno con cinco céntimos. */
export const AMBIGUOUS_AMOUNT =
  "¿Mil cincuenta o uno con cinco? Escribe 1050 para mil cincuenta, o 1,05 con coma para los decimales.";

/** Monto escrito en centavos, o `null` si está vacío, es ambiguo o no es válido. */
export function enteredAmountCents(text: string): number | null {
  if (isAmbiguousThousands(text)) return null;
  const parsed = parseDecimalInput(text);
  if (parsed === null || Number.isNaN(parsed) || parsed <= 0) return null;
  const cents = toCents(parsed);
  return Number.isNaN(cents) ? null : cents;
}

/** Error del monto que el formulario detecta antes de enviar, o `null`. */
export function amountError(text: string): string | null {
  if (text.trim() === "") return "Escribe el monto del abono.";
  return isAmbiguousThousands(text) ? AMBIGUOUS_AMOUNT : null;
}
