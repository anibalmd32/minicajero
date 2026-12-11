import { onAppLinkOpened } from "../../platform/deep-link";
import { linkTargetFromUrl } from "./link-target";

const HANDLED_KEY = "mc.enlace-atendido";

function followOnce(url: string): void {
  const target = linkTargetFromUrl(url);
  if (!target || sessionStorage.getItem(HANDLED_KEY) === url) return;
  sessionStorage.setItem(HANDLED_KEY, url);
  window.location.assign(target);
}

/**
 * Lleva los enlaces de vínculo (App Links) a «Tengo un código» con el código ya puesto. El enlace del arranque se
 * sigue una sola vez: la app lo recuerda mientras está abierta y cada página lo vería otra vez.
 */
export function followAppLinks(): void {
  void onAppLinkOpened(followOnce);
}
