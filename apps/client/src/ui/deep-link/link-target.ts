const LINK_PATH = "/vincular";
const LINK_CODE = /^[0-9A-HJKMNP-TV-Z]{8}$/;

/**
 * Página de la app que abre un enlace de vínculo (`https://<dominio>/vincular#c=<código>`): `/vincular#c=<código>`.
 * `null` si el enlace no es de vínculo o el código no tiene la forma de uno (8 símbolos de Crockford).
 */
export function linkTargetFromUrl(url: string): string | null {
  const parsed = URL.parse(url);
  if (parsed?.protocol !== "https:") return null;
  if (parsed.pathname.replace(/\/+$/, "") !== LINK_PATH) return null;
  const code = (new URLSearchParams(parsed.hash.slice(1)).get("c") ?? "").replace(/-/g, "").toUpperCase();
  return LINK_CODE.test(code) ? `${LINK_PATH}#c=${code}` : null;
}
