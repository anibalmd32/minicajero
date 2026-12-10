/** Valores admitidos en la consulta; `undefined`, `null` y `""` se omiten. */
export type QueryParams = Record<string, string | number | boolean | null | undefined>;

/** Ruta con su consulta codificada: `pathWithQuery("/products", { q: "café" })`. */
export function pathWithQuery(path: string, query: QueryParams = {}): string {
  const params = new URLSearchParams();
  for (const [key, value] of Object.entries(query)) {
    if (value === undefined || value === null || value === "") continue;
    params.set(key, String(value));
  }
  const search = params.toString();
  return search === "" ? path : `${path}?${search}`;
}
