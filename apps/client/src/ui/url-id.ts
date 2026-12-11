const UUID = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;

/** Indica si el texto es un UUID. */
export function isUuid(value: string): boolean {
  return UUID.test(value);
}

/** Identificador de la consulta (`?id=<uuid>`), o `null` si falta o no es un UUID. */
export function readIdParam(search: string, name = "id"): string | null {
  const value = new URLSearchParams(search).get(name)?.trim() ?? "";
  return isUuid(value) ? value.toLowerCase() : null;
}
