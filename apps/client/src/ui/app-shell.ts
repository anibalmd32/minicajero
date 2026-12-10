import { requireAccess } from "../api/access";
import { getSession, type SessionBody } from "../api/auth";
import { getSettings } from "../api/settings";
import { startRealtime } from "../realtime/start";
import { publishSession } from "./current-session";
import { bindLinkModal } from "./link-device/link-modal";
import { mountLiveIndicator } from "./live-indicator";
import { bindLogoutButtons } from "./logout";
import { bindModalTriggers } from "./modal";
import { setDisplayCurrency } from "./money-preferences";
import { keepMoneyUpdated } from "./money-render";
import { mountNavStatus } from "./nav-status";

async function loadDisplayCurrency(): Promise<void> {
  const settings = await getSettings({ redirectOnUnauthorized: false }).catch(() => null);
  if (settings) setDisplayCurrency(settings.display_currency);
}

async function pageSession(): Promise<SessionBody | null> {
  if (document.body.dataset.requiereSesion === "true") return requireAccess();
  return getSession().catch(() => null);
}

/** Arranca lo común de toda página con barra: sesión, tiempo real, modales, montos, tasa y «Salir». */
export async function startAppShell(): Promise<void> {
  bindModalTriggers();
  bindLogoutButtons();
  keepMoneyUpdated();
  bindLinkModal();
  const session = await pageSession();
  publishSession(session);
  mountNavStatus();
  if (session) {
    mountLiveIndicator();
    startRealtime(session);
  }
  await loadDisplayCurrency();
}
