/** Qué hacer cuando el servidor cierra el WebSocket. */
export type CloseAction = "revoked" | "too-many" | "blocked" | "check-session" | "retry";

const SESSION_CLOSED = 4001;
const HELLO_MISSING = 4002;
const TOO_MANY_CONNECTIONS = 4003;
const ORIGIN_NOT_ALLOWED = 4005;

/**
 * 4001: sesión revocada o vencida. 4002: el servidor no reconoció la sesión al conectar; en la web es lo que
 * responde a una cookie revocada, así que se comprueba la sesión y se reintenta. 4003: más de 3 conexiones del
 * dispositivo, no se reintenta en bucle. 4005: origen no permitido, reintentar no lo arregla. El resto (4004,
 * 1006, 1011…) se reintenta con espera.
 */
export function closeAction(code: number): CloseAction {
  if (code === SESSION_CLOSED) return "revoked";
  if (code === HELLO_MISSING) return "check-session";
  if (code === TOO_MANY_CONNECTIONS) return "too-many";
  if (code === ORIGIN_NOT_ALLOWED) return "blocked";
  return "retry";
}
