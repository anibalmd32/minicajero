import { tauriCspOverride } from "./tauri-csp";

/** Dominio de los App Links: `PUBLIC_APP_LINK_HOST` o, si falta, el de la API. */
export function appLinkHost(env: Record<string, string | undefined>): string | null {
  const explicit = env.PUBLIC_APP_LINK_HOST?.trim();
  if (explicit) return explicit;
  return URL.parse(env.PUBLIC_API_URL?.trim() ?? "")?.hostname || null;
}

/** Parche de configuración de Tauri para un build de Android: CSP de su API y App Links de su dominio. */
export function androidBuildConfig(env: Record<string, string | undefined>) {
  const host = appLinkHost(env);
  const links = host ? [{ scheme: ["https"], host, pathPrefix: ["/vincular"], appLink: true }] : [];
  return { ...tauriCspOverride(env.PUBLIC_API_URL), plugins: { "deep-link": { mobile: links } } };
}
