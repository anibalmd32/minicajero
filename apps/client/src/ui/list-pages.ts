const integerFormat = new Intl.NumberFormat("es-VE");

/** Página de un listado paginado de la API. */
export type ListPage<T> = { items: T[]; total: number; limit: number; offset: number };

/** Sustantivo de un listado en singular y plural: `{ one: "cliente", other: "clientes" }`. */
export type Noun = { one: string; other: string };

/** Texto del contador: `12 clientes` o `21–40 de 57 clientes`. */
export function pageCountLabel(page: ListPage<unknown>, noun: Noun): string {
  const word = page.total === 1 ? noun.one : noun.other;
  if (page.total <= page.items.length) return `${integerFormat.format(page.total)} ${word}`;
  const first = page.offset + 1;
  const last = page.offset + page.items.length;
  return `${integerFormat.format(first)}–${integerFormat.format(last)} de ${integerFormat.format(page.total)} ${word}`;
}

/** Desplazamiento de la página anterior, o `null` si ya es la primera. */
export function previousOffset(page: ListPage<unknown>): number | null {
  return page.offset <= 0 ? null : Math.max(0, page.offset - page.limit);
}

/** Desplazamiento de la página siguiente, o `null` si ya es la última. */
export function nextOffset(page: ListPage<unknown>): number | null {
  const next = page.offset + page.limit;
  return next >= page.total ? null : next;
}

/** Desplazamiento de la última página con elementos (tras borrar el último de una página). */
export function lastPageOffset(total: number, pageSize: number): number {
  return Math.max(0, Math.floor((total - 1) / pageSize) * pageSize);
}
