import { type ListPage, lastPageOffset } from "./list-pages";

/** Carga una página del listado desde un desplazamiento. */
export type PageLoad<T> = (offset: number) => Promise<ListPage<T>>;

/** Resultado de una carga: la página, el error, o `null` si otra petición más nueva la dejó sin efecto. */
export type LoadOutcome<T> = { page: ListPage<T> } | { error: unknown } | null;

async function loadExisting<T>(load: PageLoad<T>, offset: number): Promise<ListPage<T>> {
  const page = await load(offset);
  if (page.items.length > 0 || page.total === 0) return page;
  return load(lastPageOffset(page.total, page.limit));
}

/**
 * Cargador donde solo cuenta la última petición: si una respuesta vieja llega después de una nueva, se descarta.
 * Si la página pedida quedó más allá del final (se borraron sus filas), carga la última que tiene elementos.
 */
export function createLatestLoader<T>(load: PageLoad<T>): (offset: number) => Promise<LoadOutcome<T>> {
  let latest = 0;
  return async (offset) => {
    const request = ++latest;
    try {
      const page = await loadExisting(load, offset);
      return request === latest ? { page } : null;
    } catch (error) {
      return request === latest ? { error } : null;
    }
  };
}

/** Cargas de un listado: ir a una página, refrescar la que se ve y saber si hay una carga en curso. */
export type ListLoads = {
  go: (offset: number, quiet: boolean) => Promise<void>;
  refresh: () => Promise<void>;
  busy: () => boolean;
  wanted: () => number;
};

/** Lo que el coordinador necesita del listado. `shown` es el desplazamiento en pantalla, o `null` si no hay nada. */
export type ListLoadHooks<T> = {
  load: PageLoad<T>;
  onStart: (quiet: boolean) => void;
  onOutcome: (outcome: Exclude<LoadOutcome<T>, null>, quiet: boolean) => void;
  shown: () => number | null;
};

/**
 * Coordina las cargas de un listado con cambios en vivo. `refresh` nunca pisa una carga en curso (la búsqueda o el
 * cambio de página del usuario): la marca como vieja y, al terminar, hace una sola recarga silenciosa de lo que se
 * ve, por muchos avisos que hayan llegado. La promesa de `refresh` se cumple cuando el listado ya está al día.
 */
export function createListLoads<T>(hooks: ListLoadHooks<T>): ListLoads {
  const latest = createLatestLoader(hooks.load);
  const waiting: Array<() => void> = [];
  let pending = 0;
  let stale = false;
  let wanted = 0;
  const go = async (offset: number, quiet: boolean): Promise<void> => {
    wanted = offset;
    pending += 1;
    hooks.onStart(quiet);
    const outcome = await latest(offset);
    pending -= 1;
    if (outcome !== null) hooks.onOutcome(outcome, quiet);
    if (pending > 0) return;
    if (stale) return refreshShown();
    for (const done of waiting.splice(0)) done();
  };
  const refreshShown = () => {
    stale = false;
    return go(hooks.shown() ?? wanted, hooks.shown() !== null);
  };
  const refresh = () => {
    const settled = new Promise<void>((resolve) => waiting.push(resolve));
    if (pending === 0) void refreshShown();
    else stale = true;
    return settled;
  };
  return { go, refresh, busy: () => pending > 0, wanted: () => wanted };
}
