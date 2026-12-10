/** Almacén clave-valor del cursor (en el navegador, `localStorage`). */
export type CursorStorage = Pick<Storage, "getItem" | "setItem">;

/** Cursor de eventos de un negocio: el último `seq` procesado por esta pestaña. */
export type EventCursor = {
  current: () => number | null;
  advance: (seq: number) => boolean;
};

function readSeq(storage: CursorStorage, key: string): number | null {
  const value = Number(storage.getItem(key));
  return Number.isSafeInteger(value) && value > 0 ? value : null;
}

/** Clave del cursor de un negocio en el almacén. */
export function cursorKey(businessId: string): string {
  return `mc.cursor.${businessId}`;
}

/**
 * Cursor que solo avanza. Cada pestaña lleva el suyo en memoria (para no saltarse eventos al reconectar) y guarda
 * el mayor visto por cualquiera, así otra pestaña nunca lo hace retroceder. `advance` devuelve `false` si el
 * evento ya se procesó.
 */
export function createCursor(storage: CursorStorage, businessId: string): EventCursor {
  const key = cursorKey(businessId);
  let seq = readSeq(storage, key);
  return {
    current: () => seq,
    advance: (next) => {
      if (!Number.isSafeInteger(next) || (seq !== null && next <= seq)) return false;
      seq = next;
      const stored = readSeq(storage, key);
      if (stored === null || next > stored) storage.setItem(key, String(next));
      return true;
    },
  };
}
