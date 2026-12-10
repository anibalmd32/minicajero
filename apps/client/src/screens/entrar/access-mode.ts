import type { Platform } from "../../platform/runtime";

/** Estados de la página de acceso. */
export type AccessMode = "entrar" | "codigo" | "activar";

const MODES: readonly AccessMode[] = ["entrar", "codigo", "activar"];

const REASONS: Record<string, string> = {
  desvinculado: "Este dispositivo fue desvinculado. Entra de nuevo o vincúlalo con un código.",
};

/** Estado inicial: el de `?modo=` si es válido; si no, «Tengo un código» en Android y «Entrar» en el resto. */
export function initialMode(platform: Platform, search: string): AccessMode {
  const requested = new URLSearchParams(search).get("modo");
  const mode = MODES.find((candidate) => candidate === requested);
  if (mode) return mode;
  return platform === "android" ? "codigo" : "entrar";
}

/** Aviso por el que se llegó a la página (`?motivo=`), o `null`. */
export function reasonMessage(search: string): string | null {
  const reason = new URLSearchParams(search).get("motivo");
  return reason === null ? null : (REASONS[reason] ?? null);
}

/** Código de vínculo del fragmento `#c=<código>`, o `null`. */
export function linkCodeFromHash(hash: string): string | null {
  const code = new URLSearchParams(hash.replace(/^#/, "")).get("c")?.trim() ?? "";
  return code === "" ? null : code;
}
