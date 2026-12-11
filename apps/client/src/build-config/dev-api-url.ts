const DEV_PORT = 4321;

/**
 * Dirección de la API para `tauri android dev`. El WebView de Android no entrega el cuerpo de los POST que pasan
 * por `tauri.localhost`, así que la app habla con el servidor de Astro de la PC, que reenvía `/api` a la API.
 */
export function androidDevApiUrl(env: Record<string, string | undefined>): string | undefined {
  if (env.PUBLIC_API_URL || env.TAURI_ENV_PLATFORM !== "android" || !env.TAURI_DEV_HOST) return env.PUBLIC_API_URL;
  return `http://${env.TAURI_DEV_HOST}:${DEV_PORT}`;
}

type NetworkAddress = { address: string; family: string | number; internal: boolean };

function lanRank(address: string): number {
  if (address.startsWith("192.168.")) return 0;
  if (/^172\.(1[6-9]|2\d|3[01])\./.test(address)) return 1;
  if (address.startsWith("10.")) return 2;
  return 3;
}

/** Elige la IPv4 de la LAN de la PC (prefiere 192.168.x, la del Wi-Fi de casa o del negocio). */
export function pickLanAddress(interfaces: Record<string, NetworkAddress[] | undefined>): string | undefined {
  const candidates = Object.values(interfaces)
    .flatMap((addresses) => addresses ?? [])
    .filter((entry) => !entry.internal && (entry.family === "IPv4" || entry.family === 4))
    .map((entry) => entry.address)
    .filter((address) => lanRank(address) < 3);
  return candidates.sort((left, right) => lanRank(left) - lanRank(right))[0];
}
