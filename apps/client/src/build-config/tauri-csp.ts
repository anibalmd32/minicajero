const BASE_CONNECT_SOURCES = ["'self'", "ipc:", "http://ipc.localhost"];

/** Orígenes HTTP y WebSocket de la API que la CSP de Tauri debe permitir. Vacío si la API es del mismo origen. */
export function apiConnectSources(apiUrl: string | undefined): string[] {
  const url = URL.parse((apiUrl ?? "").trim());
  if (!url || (url.protocol !== "https:" && url.protocol !== "http:")) return [];
  const socket = url.protocol === "https:" ? "wss:" : "ws:";
  return [url.origin, `${socket}//${url.host}`];
}

/** Parche de configuración de Tauri que abre `connect-src` solo a la API de este build. */
export function tauriCspOverride(apiUrl: string | undefined): { app: { security: { csp: Record<string, string> } } } {
  const sources = [...BASE_CONNECT_SOURCES, ...apiConnectSources(apiUrl)];
  return { app: { security: { csp: { "connect-src": sources.join(" ") } } } };
}
