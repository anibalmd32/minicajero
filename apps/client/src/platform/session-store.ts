/** Dónde se guarda el token de la sesión del dispositivo. */
export type SessionStore = {
  read: () => Promise<string | null>;
  save: (token: string) => Promise<void>;
  clear: () => Promise<void>;
};

/** Almacén de la web: no guarda nada, la sesión va en una cookie `HttpOnly`. */
export const WEB_SESSION_STORE: SessionStore = {
  read: async () => null,
  save: async () => undefined,
  clear: async () => undefined,
};

/**
 * Envuelve el almacén del sistema con una copia en memoria: lee una sola vez y, si el sistema falla, la sesión
 * sigue viva hasta cerrar la app sin escribir el token en ningún archivo.
 */
export function cachedSessionStore(system: SessionStore): SessionStore {
  let cached: string | null | undefined;
  return {
    read: async () => {
      if (cached === undefined) cached = await system.read().catch(() => null);
      return cached;
    },
    save: async (token) => {
      cached = token;
      await system.save(token).catch(() => undefined);
    },
    clear: async () => {
      cached = null;
      await system.clear().catch(() => undefined);
    },
  };
}
