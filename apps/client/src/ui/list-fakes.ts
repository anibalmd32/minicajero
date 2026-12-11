import type { ListPage } from "./list-pages";

/** Página de textos para las pruebas. */
export type Page = ListPage<string>;

/** Carga falsa: cada petición queda pendiente hasta que la prueba la resuelve o la rechaza. */
export function deferred() {
  const pending = new Map<number, { resolve: (page: Page) => void; reject: (error: unknown) => void }>();
  const offsets: number[] = [];
  const load = (offset: number) => {
    offsets.push(offset);
    return new Promise<Page>((resolve, reject) => pending.set(offset, { resolve, reject }));
  };
  return { load, pending, offsets };
}

/** Página de prueba. */
export const page = (offset: number, items: string[], total = items.length): Page => ({
  items,
  total,
  limit: 20,
  offset,
});
