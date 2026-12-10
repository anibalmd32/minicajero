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
