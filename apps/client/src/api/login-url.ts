/** Ruta de la página de acceso. */
export const LOGIN_PATH = "/entrar";

const NEXT_PARAM = "next";
const HOME_PATH = "/";
const LAST_CONTROL_CODE = 0x1f;
const DELETE_CODE = 0x7f;

function hasUnsafeCharacter(value: string): boolean {
  for (const character of value) {
    const code = character.codePointAt(0) ?? 0;
    if (character === "\\" || code <= LAST_CONTROL_CODE || code === DELETE_CODE) return true;
  }
  return false;
}

function isLoginPath(path: string): boolean {
  const pathname = path.split(/[?#]/, 1)[0] ?? "";
  return pathname.replace(/\/+$/, "") === LOGIN_PATH;
}

/**
 * Ruta interna segura para volver después de entrar, o `null`. Solo acepta rutas que empiezan por una sola `/`:
 * rechaza `//`, `\`, esquemas como `javascript:` y caracteres de control como los saltos de línea.
 */
export function safeNextPath(raw: string | null): string | null {
  if (raw === null || !raw.startsWith("/") || raw.startsWith("//")) return null;
  if (hasUnsafeCharacter(raw)) return null;
  return isLoginPath(raw) ? null : raw;
}

/** Destino después de entrar: el `next` de la consulta si es seguro, o el inicio. */
export function loginDestination(search: string): string {
  return safeNextPath(new URLSearchParams(search).get(NEXT_PARAM)) ?? HOME_PATH;
}

/** Enlace a la página de acceso que recuerda la página pedida y, si se da, el motivo. */
export function loginUrl(pathname: string, search: string, reason?: string): string {
  const params = new URLSearchParams();
  const next = safeNextPath(`${pathname}${search}`);
  if (next !== null && next !== HOME_PATH) params.set(NEXT_PARAM, next);
  if (reason !== undefined) params.set("motivo", reason);
  const query = params.toString();
  return query === "" ? LOGIN_PATH : `${LOGIN_PATH}?${query}`;
}
