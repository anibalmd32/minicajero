import { ApiError, endLocalSession, isServerUnreachable } from "./api";
import { getSession, type SessionBody } from "./auth";
import { waitForServer } from "./server-status";

const never = () => new Promise<never>(() => undefined);

/**
 * Sesión del dispositivo para una página privada. Sin sesión lleva a `/entrar` y nunca resuelve, para que la
 * página no cargue datos. Sin conexión espera a que el servidor vuelva y lo intenta de nuevo.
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
      if (!(error instanceof ApiError) || error.status !== 401) throw error;
      await endLocalSession();
      return never();
    }
  }
}
