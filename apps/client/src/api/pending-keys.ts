const MAX_REMEMBERED = 50;

/**
 * Claves de las mutaciones cuyo resultado no se conoce (sin respuesta, o el servidor aún la procesa). Si la misma
 * mutación se repite, vuelve a salir con la misma `Idempotency-Key`: el servidor responde lo que ya hizo y no la
 * aplica dos veces.
 */
export type PendingKeys = {
  keyFor: (fingerprint: string) => string | undefined;
  remember: (fingerprint: string, key: string) => void;
  forget: (fingerprint: string) => void;
};

/** Huella de una mutación: mismo método, misma ruta y mismo cuerpo. */
export function mutationFingerprint(method: string, url: string, body: unknown): string {
  return `${method} ${url} ${JSON.stringify(body ?? null)}`;
}

/** Memoria acotada de claves pendientes; al llenarse olvida la más antigua. */
export function createPendingKeys(limit = MAX_REMEMBERED): PendingKeys {
  const keys = new Map<string, string>();
  return {
    keyFor: (fingerprint) => keys.get(fingerprint),
    remember: (fingerprint, key) => {
      keys.delete(fingerprint);
      keys.set(fingerprint, key);
      const oldest = keys.keys().next();
      if (keys.size > limit && !oldest.done) keys.delete(oldest.value);
    },
    forget: (fingerprint) => {
      keys.delete(fingerprint);
    },
  };
}
