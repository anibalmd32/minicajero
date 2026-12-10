import { ApiError, endLocalSession, isServerUnreachable } from "./api";
import { getSession, type SessionBody } from "./auth";
import { waitForServer } from "./server-status";

const RETRY_AFTER_ERROR_MS = 5000;

const never = () => new Promise<never>(() => undefined);
const pause = (ms: number) => new Promise<void>((resolve) => window.setTimeout(resolve, ms));

/**
 * Sesión del dispositivo para una página privada. Sin sesión lleva a `/entrar` y nunca resuelve, para que la
 * página no cargue datos. Sin conexión espera a que el servidor vuelva y lo intenta de nuevo; ante otro error
 * del servidor (500, 429) lo intenta de nuevo a los 5 segundos.
 */
export async function requireAccess(): Promise<SessionBody> {
  for (;;) {
    try {
      return await getSession();
    } catch (error) {
      if (isServerUnreachable(error)) {
        await waitForServer();
        continue;
      }
      if (error instanceof ApiError && error.status === 401) {
        await endLocalSession();
        return never();
      }
      await pause(RETRY_AFTER_ERROR_MS);
    }
  }
}
