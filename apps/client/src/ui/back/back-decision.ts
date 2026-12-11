/** Dónde está el usuario: en Inicio, en la entrada (sin sesión) o en otra pantalla. */
export type BackPlace = "home" | "entry" | "other";

/** Lo que importa de la pantalla para decidir qué hace el botón atrás de Android. */
export type BackState = {
  topModal: "busy" | "open" | null;
  place: BackPlace;
  canGoBack: boolean;
};

/** Qué hace el botón atrás. */
export type BackAction = "ignore" | "close-modal" | "confirm-exit" | "exit" | "go-back" | "go-home";

/**
 * Decide qué hace el botón atrás. Primero cierra el modal de arriba; si está guardando (un cobro en curso, por
 * ejemplo) no hace nada. Nunca cierra la app con un modal abierto: en Inicio pide confirmar la salida y en la
 * entrada, donde no hay nada que perder, sale.
 */
export function decideBack(state: BackState): BackAction {
  if (state.topModal === "busy") return "ignore";
  if (state.topModal === "open") return "close-modal";
  if (state.place === "home") return "confirm-exit";
  if (state.place === "entry") return "exit";
  return state.canGoBack ? "go-back" : "go-home";
}

/** Clasifica la ruta actual. */
export function backPlace(pathname: string): BackPlace {
  const normalized = pathname.replace(/\/+$/, "") || "/";
  if (normalized === "/") return "home";
  return normalized === "/entrar" ? "entry" : "other";
}
