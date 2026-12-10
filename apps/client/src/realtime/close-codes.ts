/** Qué hacer cuando el servidor cierra el WebSocket. */
export type CloseAction = "revoked" | "too-many" | "blocked" | "retry";

const SESSION_CLOSED = 4001;
const TOO_MANY_CONNECTIONS = 4003;
const ORIGIN_NOT_ALLOWED = 4005;

/**
 * 4001: sesión revocada o vencida. 4003: más de 3 conexiones del dispositivo, no se reintenta en bucle. 4005:
 * origen no permitido, reintentar no lo arregla. El resto (4002, 4004, 1006, 1011…) se reintenta con espera.
 */
export function closeAction(code: number): CloseAction {
  if (code === SESSION_CLOSED) return "revoked";
  if (code === TOO_MANY_CONNECTIONS) return "too-many";
  if (code === ORIGIN_NOT_ALLOWED) return "blocked";
  return "retry";
}
