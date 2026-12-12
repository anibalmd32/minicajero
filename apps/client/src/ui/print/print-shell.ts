import { requireAccess } from "../../api/access";
import { getExchangeRate } from "../../api/exchange-rate";
import { getSettings, type SettingsBody } from "../../api/settings";
import { setCurrentRate, setDisplayCurrency } from "../money-preferences";
import { revealPrivatePage } from "../private-page";

/**
 * Arranque de una vista imprimible: exige sesión y carga la moneda, la tasa vigente y los datos del negocio. La
 * hoja se imprime igual si los datos del negocio no llegan.
 */
export async function startPrintShell(): Promise<SettingsBody | null> {
  await requireAccess();
  revealPrivatePage();
  const [settings, rate] = await Promise.all([getSettings().catch(() => null), getExchangeRate().catch(() => null)]);
  if (settings) setDisplayCurrency(settings.display_currency);
  if (rate) setCurrentRate(rate.rate);
  return settings;
}
