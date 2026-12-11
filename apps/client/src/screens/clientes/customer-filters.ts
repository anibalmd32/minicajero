import { flagParam } from "../../ui/url-state";

/** Filtros del listado de clientes. */
export type CustomerFilters = { q: string; debtorsOnly: boolean };

/** Textos del estado vacío y qué hace su botón. */
export type CustomerEmptyState = { title: string; text: string; action: string; clears: boolean };

/** Parámetros de la URL: `?q=` y `?deudores=1`, como 1.x. */
export const SEARCH_PARAM = "q";
export const DEBTORS_PARAM = "deudores";

/** Lee los filtros de la consulta de la URL. */
export function filtersFromSearch(search: string): CustomerFilters {
  const params = new URLSearchParams(search);
  return { q: params.get(SEARCH_PARAM)?.trim() ?? "", debtorsOnly: flagParam(params, DEBTORS_PARAM) };
}

/** Indica si hay algún filtro activo. */
export function hasFilters(filters: CustomerFilters): boolean {
  return filters.q !== "" || filters.debtorsOnly;
}

function noMatchText(filters: CustomerFilters): string {
  if (filters.q === "") return "Nadie tiene saldo pendiente. Todos están al día.";
  const debtors = filters.debtorsOnly ? " con saldo pendiente" : "";
  return `No hay clientes${debtors} que coincidan con «${filters.q}». Prueba con otro nombre, documento o teléfono.`;
}

/** Mensaje del listado vacío: sin clientes todavía, o sin coincidencias para los filtros. */
export function customerEmptyState(filters: CustomerFilters): CustomerEmptyState {
  if (!hasFilters(filters)) {
    return {
      title: "Aún no hay clientes",
      text: "Registra a tus clientes para venderles fiado y saber cuánto te debe cada uno.",
      action: "Registrar el primer cliente",
      clears: false,
    };
  }
  return { title: "Ningún cliente coincide", text: noMatchText(filters), action: "Quitar filtros", clears: true };
}
