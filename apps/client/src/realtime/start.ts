import { ApiError, endLocalSession } from "../api/api";
import { apiBaseUrl } from "../api/api-url";
import { getSession, type SessionBody } from "../api/auth";
import { deviceSession } from "../platform/device-session";
import { isTauri, platform } from "../platform/runtime";
import { appEventBus } from "./bus";
import { createConnection } from "./connection";
import type { Connection } from "./connection-types";
import { createCursor } from "./cursor";
import { type LiveState, setLiveState } from "./live-status";
import { createBackoff } from "./reconnect-policy";
import { realtimeUrl } from "./socket-url";

const IDLE_TIMEOUT_MS = 60_000;
const CONNECT_TIMEOUT_MS = 8_000;

/** Motivo en `/entrar` cuando el servidor cierra por sesión revocada. */
export const REVOKED_REASON = "desvinculado";

function reportState(state: LiveState): void {
  setLiveState(state === "reconnecting" && !navigator.onLine ? "offline" : state);
}

/** El servidor no reconoció la sesión al conectar: si la API confirma que ya no existe, sale a la página de acceso. */
async function leaveIfSessionEnded(): Promise<void> {
  try {
    await getSession();
  } catch (error) {
    if (error instanceof ApiError && error.status === 401) await endLocalSession(REVOKED_REASON);
  }
}

function bindWakeUps(connection: Connection): void {
  document.addEventListener("visibilitychange", () => {
    if (document.visibilityState === "visible") connection.wake();
  });
  window.addEventListener("online", () => connection.retryNow());
  window.addEventListener("offline", () => connection.disconnect());
  window.addEventListener("pagehide", () => connection.stop());
  window.addEventListener("pageshow", (event) => {
    if (event.persisted) connection.start();
  });
}

/**
 * Abre la conexión en vivo del negocio de la sesión. Reconecta sola y al volver al primer plano. Al salir de la
 * página la cierra: el navegador guarda la página anterior en su caché de «atrás» con todo abierto, y cada una
 * ocuparía una de las 3 conexiones del dispositivo. Si la página vuelve de esa caché, reconecta desde su cursor.
 */
export function startRealtime(session: SessionBody): Connection {
  const backoff = createBackoff();
  const connection = createConnection({
    createSocket: (url) => new WebSocket(url),
    url: (since) => realtimeUrl(apiBaseUrl(), window.location.origin, since),
    helloToken: () => (isTauri() ? deviceSession.read() : Promise.resolve(null)),
    cursor: createCursor(sessionStorage, localStorage, session.business.id),
    bus: appEventBus(),
    setState: reportState,
    onRevoked: () => void endLocalSession(REVOKED_REASON),
    onSessionDoubt: () => void leaveIfSessionEnded(),
    nextDelay: backoff.next,
    resetDelay: backoff.reset,
    setTimer: (run, ms) => window.setTimeout(run, ms),
    clearTimer: (id) => window.clearTimeout(id),
    idleTimeoutMs: IDLE_TIMEOUT_MS,
    connectTimeoutMs: CONNECT_TIMEOUT_MS,
    isVisible: () => platform() !== "android" || document.visibilityState === "visible",
  });
  bindWakeUps(connection);
  connection.start();
  return connection;
}
