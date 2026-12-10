import { requireAccess } from "../api/access";
import { getSettings } from "../api/settings";
import { bindLogoutButtons } from "./logout";
import { bindModalTriggers } from "./modal";
import { setDisplayCurrency } from "./money-preferences";
import { keepMoneyUpdated } from "./money-render";
import { mountNavStatus } from "./nav-status";

async function loadDisplayCurrency(): Promise<void> {
  const settings = await getSettings({ redirectOnUnauthorized: false }).catch(() => null);
  if (settings) setDisplayCurrency(settings.display_currency);
}

/** Arranca lo común de toda página con barra: sesión, modales, montos, tasa y botón «Salir». */
export async function startAppShell(): Promise<void> {
  bindModalTriggers();
  bindLogoutButtons();
  keepMoneyUpdated();
  if (document.body.dataset.requiereSesion === "true") await requireAccess();
  mountNavStatus();
  await loadDisplayCurrency();
}
