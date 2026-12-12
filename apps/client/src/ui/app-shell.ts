import { requireAccess } from "../api/access";
import { getSession, type SessionBody } from "../api/auth";
import { getSettings } from "../api/settings";
import { onEvent, onResync } from "../realtime/bus";
import type { Connection } from "../realtime/connection-types";
import { startRealtime } from "../realtime/start";
import { publishSession } from "./current-session";
import { bindLinkModal } from "./link-device/link-modal";
import { mountLiveIndicator } from "./live-indicator";
import { bindLogoutButtons } from "./logout";
import { mountLowStockNotifier, setLowStockThreshold } from "./low-stock-notifier";
import { bindModalTriggers } from "./modal";
import { setDisplayCurrency } from "./money-preferences";
import { keepMoneyUpdated } from "./money-render";
import { mountNavStatus } from "./nav-status";
import { revealPrivatePage } from "./private-page";
import { showWelcome } from "./welcome";

async function loadBusinessSettings(): Promise<void> {
  const settings = await getSettings({ redirectOnUnauthorized: false }).catch(() => null);
  if (!settings) return;
  setDisplayCurrency(settings.display_currency);
  setLowStockThreshold(settings.low_stock_threshold);
}

async function pageSession(): Promise<SessionBody | null> {
  if (document.body.dataset.requiereSesion !== "true") return getSession().catch(() => null);
  const session = await requireAccess();
  revealPrivatePage();
  return session;
}

/** Arranca lo común de toda página con barra: sesión, tiempo real, modales, montos, tasa y «Salir». */
export async function startAppShell(): Promise<void> {
  let live: Connection | null = null;
  bindModalTriggers();
  bindLogoutButtons({ pause: () => live?.stop(), resume: () => live?.start() });
  keepMoneyUpdated();
  bindLinkModal();
  const session = await pageSession();
  publishSession(session);
  if (session) showWelcome();
  mountNavStatus();
  if (session) {
    mountLiveIndicator();
    mountLowStockNotifier();
    live = startRealtime(session);
  }
  onEvent("settings.changed", (change) => setDisplayCurrency(change.settings.display_currency));
  onResync(() => void loadBusinessSettings());
  await loadBusinessSettings();
}
