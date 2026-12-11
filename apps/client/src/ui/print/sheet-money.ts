import { bsCentsOf, moneyText } from "../money";
import { currentRate, displayCurrency } from "../money-preferences";

/**
 * Monto para la hoja impresa: `$ 10,00 (Bs 365,00)` en la moneda principal. Con `bsCents` usa el snapshot; sin él,
 * la tasa vigente.
 */
export function sheetAmount(usdCents: number, bsCents?: number): string {
  const text = moneyText(usdCents, bsCentsOf(usdCents, currentRate(), bsCents), displayCurrency());
  return `${text.primary} ${text.secondary}`;
}
