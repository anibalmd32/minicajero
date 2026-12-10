import type { SessionBody } from "../api/auth";

let publish: (session: SessionBody | null) => void = () => undefined;
const ready = new Promise<SessionBody | null>((resolve) => {
  publish = resolve;
});

/** Publica la sesión de la página cuando la barra la conoce. */
export function publishSession(session: SessionBody | null): void {
  publish(session);
}

/** Sesión de la página (o `null` si no hay), cuando esté disponible. */
export function currentSession(): Promise<SessionBody | null> {
  return ready;
}
