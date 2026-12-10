/** Almacén clave-valor del cursor (en el navegador, `sessionStorage` y `localStorage`). */
export type CursorStorage = Pick<Storage, "getItem" | "setItem">;

/** Cursor de eventos de un negocio: el último `seq` procesado por esta pestaña. */
export type EventCursor = {
  current: () => number | null;
  advance: (seq: number) => boolean;
  reset: (seq: number) => void;
  takeFreshStart: () => boolean;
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
 * Cursor de una pestaña. `tab` guarda lo que esta pestaña procesó y sobrevive al cambiar de página: desde ahí se
 * reconecta sin saltarse eventos. `shared` guarda el mayor visto por cualquier pestaña y solo da el punto de
 * partida a una pestaña nueva; como ese punto puede ir por delante de los datos que la página ya cargó,
 * `takeFreshStart` avisa (una sola vez) de que hay que recargarlos al conectar.
 *
 * `advance` solo avanza y devuelve `false` si el evento ya se procesó. `reset` acepta también un valor menor: lo
 * usa `resync`, cuando el servidor dice que el cursor ya no vale.
 */
export function createCursor(tab: CursorStorage, shared: CursorStorage, businessId: string): EventCursor {
  const key = cursorKey(businessId);
  const own = readSeq(tab, key);
  let seq = own ?? readSeq(shared, key);
  let fresh = own === null;
  const store = (next: number) => {
    seq = next;
    tab.setItem(key, String(next));
  };
  return {
    current: () => seq,
    advance: (next) => {
      if (!Number.isSafeInteger(next) || (seq !== null && next <= seq)) return false;
      store(next);
      const stored = readSeq(shared, key);
      if (stored === null || next > stored) shared.setItem(key, String(next));
      return true;
    },
    reset: (next) => {
      if (!Number.isSafeInteger(next) || next < 0) return;
      store(next);
      shared.setItem(key, String(next));
    },
    takeFreshStart: () => {
      const wasFresh = fresh;
      fresh = false;
      return wasFresh;
    },
  };
}
