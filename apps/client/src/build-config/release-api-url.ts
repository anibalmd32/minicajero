/** Motivo por el que una `PUBLIC_API_URL` no sirve para una versión publicada; `null` si sirve. */
export function releaseApiUrlProblem(configured: string | undefined): string | null {
  const text = (configured ?? "").trim();
  if (!text) return "Falta PUBLIC_API_URL: la app publicada necesita la dirección HTTPS del servidor.";
  const url = URL.parse(text);
  if (!url) return `PUBLIC_API_URL no es una dirección válida: ${text}`;
  if (url.protocol !== "https:") return `PUBLIC_API_URL debe usar https:// en la versión publicada: ${text}`;
  if (url.username || url.password || url.search || url.hash) {
    return `PUBLIC_API_URL no puede llevar usuario, contraseña, consulta ni fragmento: ${text}`;
  }
  return null;
}

/** Indica si el build actual es una versión publicada de Android, según las variables que fija Tauri. */
export function isAndroidRelease(env: Record<string, string | undefined>): boolean {
  return env.TAURI_ENV_PLATFORM === "android" && env.TAURI_ENV_DEBUG !== "true";
}
