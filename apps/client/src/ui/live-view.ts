import type { LiveState } from "../realtime/live-status";
import type { StatusTone } from "./rate-status";

/** Cómo se muestra el estado de la conexión en vivo. */
export type LiveView = { tone: StatusTone; label: string; detail: string };

const VIEWS: Record<LiveState, LiveView> = {
  connecting: {
    tone: "neutral",
    label: "Conectando",
    detail: "Conectando con MiniCajero para ver los cambios al momento.",
  },
  live: { tone: "success", label: "En vivo", detail: "Los cambios de otros dispositivos llegan al momento." },
  reconnecting: { tone: "warning", label: "Reconectando", detail: "Se perdió la conexión. Reconectando sola." },
  offline: {
    tone: "warning",
    label: "Sin conexión",
    detail: "Sin conexión. Los cambios de otros dispositivos no llegan.",
  },
  "too-many": {
    tone: "warning",
    label: "Pausado",
    detail: "Este equipo ya tiene 3 ventanas abiertas en vivo. Cierra una y vuelve a esta.",
  },
};

/** Texto y tono del indicador en vivo. */
export function describeLiveState(state: LiveState): LiveView {
  return VIEWS[state];
}
