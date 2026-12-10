import { linkCodeFromHash } from "../entrar/access-mode";

const captured = linkCodeFromHash(window.location.hash);
if (window.location.hash !== "") {
  window.history.replaceState(null, "", `${window.location.pathname}${window.location.search}`);
}

/** Código que traía el enlace `#c=`, ya quitado de la URL y del historial. */
export function capturedLinkCode(): string | null {
  return captured;
}
