import { getHealth } from "../api/health";
import { onServerStatus } from "../api/server-status";

const RETRY_EVERY_MS = 3000;

type OfflineScreen = { root: HTMLElement; retry: HTMLButtonElement; status: HTMLElement };

function screenElements(): OfflineScreen | null {
  const root = document.getElementById("sin-conexion");
  const retry = root?.querySelector("[data-reintentar]");
  const status = root?.querySelector<HTMLElement>("[data-intento]");
  if (!root || !(retry instanceof HTMLButtonElement) || !status) return null;
  return { root, retry, status };
}

function setVisible(screen: OfflineScreen, visible: boolean): void {
  screen.root.classList.toggle("hidden", !visible);
  screen.root.classList.toggle("flex", visible);
  document.documentElement.classList.toggle("overflow-hidden", visible);
  if (visible) screen.retry.focus();
}

async function checkServer(screen: OfflineScreen): Promise<void> {
  screen.retry.disabled = true;
  screen.status.textContent = "Intentando de nuevo";
  await getHealth().catch(() => undefined);
  screen.retry.disabled = false;
}

/** Muestra la pantalla «Sin conexión» mientras el servidor no responde y lo reintenta solo. */
export function bindOfflineScreen(): void {
  const screen = screenElements();
  if (!screen) return;
  let timer: number | undefined;
  const stop = () => window.clearInterval(timer);
  onServerStatus((reachable) => {
    setVisible(screen, !reachable);
    stop();
    if (!reachable) timer = window.setInterval(() => void checkServer(screen), RETRY_EVERY_MS);
  });
  screen.retry.addEventListener("click", () => void checkServer(screen));
  window.addEventListener("online", () => {
    if (!screen.root.classList.contains("hidden")) void checkServer(screen);
  });
}
