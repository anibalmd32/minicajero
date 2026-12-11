/** Valores de filtro que se guardan en la URL; vacío o `false` los quita. */
export type UrlParams = Record<string, string | boolean>;

/** Ruta, consulta y fragmento con los parámetros aplicados, sin tocar los demás. */
export function urlWithParams(href: string, params: UrlParams): string {
  const url = new URL(href);
  for (const [name, value] of Object.entries(params)) {
    if (value === "" || value === false) url.searchParams.delete(name);
    else url.searchParams.set(name, value === true ? "1" : value);
  }
  return `${url.pathname}${url.search}${url.hash}`;
}

/** Lee un parámetro de bandera: `1` o `true`. */
export function flagParam(params: URLSearchParams, name: string): boolean {
  const value = params.get(name)?.trim().toLowerCase() ?? "";
  return value === "1" || value === "true";
}

/** Refleja los filtros en la URL sin crear una entrada nueva en el historial. */
export function replaceUrlParams(params: UrlParams): void {
  window.history.replaceState(window.history.state, "", urlWithParams(window.location.href, params));
}

/** Quita un parámetro de un solo uso y dice si estaba: `?nuevo=1` abre el modal de alta. */
export function consumeFlag(name: string): boolean {
  const present = flagParam(new URLSearchParams(window.location.search), name);
  if (present) replaceUrlParams({ [name]: false });
  return present;
}
