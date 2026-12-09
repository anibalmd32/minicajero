/** Base de la API sin barra final. Vacía en la web servida junto a la API (mismo origen). */
export function apiBaseUrl(configured: string | undefined = import.meta.env.PUBLIC_API_URL): string {
  return (configured ?? "").trim().replace(/\/+$/, "");
}

/** URL completa de una ruta de la API, p. ej. `apiUrl("/health")`. */
export function apiUrl(path: string, base: string = apiBaseUrl()): string {
  return `${base}/api/v1${path.startsWith("/") ? path : `/${path}`}`;
}
