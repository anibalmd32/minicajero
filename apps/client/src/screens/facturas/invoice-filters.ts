import type { InvoiceStatus } from "../../api/generated/InvoiceStatus";
import type { QueryParams } from "../../api/query";
import { businessDate } from "../../ui/business-day";
import { isUuid } from "../../ui/url-id";

/** Filtros del listado de facturas. */
export type InvoiceFilters = {
  q: string;
  status: InvoiceStatus | null;
  customerId: string | null;
  from: string;
  to: string;
};

/** Atajo de fechas. */
export type DatePreset = "today" | "week" | "month";

/** Parámetros de la URL, los mismos de 1.x. */
export const PARAMS = { q: "q", status: "estado", customer: "cliente", from: "desde", to: "hasta" } as const;

/** Valor de `?estado=` para cada estado. */
export const STATUS_PARAMS: Record<InvoiceStatus, string> = {
  paid: "pagadas",
  pending: "pendientes",
  void: "anuladas",
};

const DATE = /^\d{4}-\d{2}-\d{2}$/;
const DAY_MS = 86_400_000;

function readStatus(value: string | null): InvoiceStatus | null {
  const entry = Object.entries(STATUS_PARAMS).find(([, param]) => param === value?.trim().toLowerCase());
  return entry ? (entry[0] as InvoiceStatus) : null;
}

function readDate(value: string | null): string {
  const text = value?.trim() ?? "";
  return DATE.test(text) && !Number.isNaN(Date.parse(`${text}T00:00:00Z`)) ? text : "";
}

/** Lee los filtros de la URL; lo que no se entiende se ignora. */
export function filtersFromSearch(search: string): InvoiceFilters {
  const params = new URLSearchParams(search);
  const customer = params.get(PARAMS.customer)?.trim() ?? "";
  const dates = [readDate(params.get(PARAMS.from)), readDate(params.get(PARAMS.to))].sort();
  const bothDates = dates[0] !== "" && dates[1] !== "";
  return {
    q: params.get(PARAMS.q)?.trim().slice(0, 100) ?? "",
    status: readStatus(params.get(PARAMS.status)),
    customerId: isUuid(customer) ? customer.toLowerCase() : null,
    from: bothDates ? (dates[0] ?? "") : readDate(params.get(PARAMS.from)),
    to: bothDates ? (dates[1] ?? "") : readDate(params.get(PARAMS.to)),
  };
}

/** Filtros como parámetros de la URL. */
export function filtersToParams(filters: InvoiceFilters): Record<string, string> {
  return {
    [PARAMS.q]: filters.q,
    [PARAMS.status]: filters.status ? STATUS_PARAMS[filters.status] : "",
    [PARAMS.customer]: filters.customerId ?? "",
    [PARAMS.from]: filters.from,
    [PARAMS.to]: filters.to,
  };
}

/** Filtros como consulta de `GET /invoices`. */
export function filtersToQuery(filters: InvoiceFilters): QueryParams {
  return { q: filters.q, status: filters.status, customer_id: filters.customerId, from: filters.from, to: filters.to };
}

/** Indica si hay algún filtro activo. */
export function hasFilters(filters: InvoiceFilters): boolean {
  return Object.values(filters).some((value) => value !== "" && value !== null);
}

/** Rango de un atajo en días del negocio (hora de Venezuela), terminando hoy. La semana empieza el lunes. */
export function presetRange(preset: DatePreset, now: Date): { from: string; to: string } {
  const to = businessDate(now);
  if (preset === "today") return { from: to, to };
  if (preset === "month") return { from: `${to.slice(0, 8)}01`, to };
  const today = new Date(`${to}T00:00:00.000Z`);
  const sinceMonday = (today.getUTCDay() + 6) % 7;
  return { from: new Date(today.getTime() - sinceMonday * DAY_MS).toISOString().slice(0, 10), to };
}

/** Textos del listado vacío y si su botón quita filtros. */
export function invoiceEmptyState(filters: InvoiceFilters): { title: string; text: string; clears: boolean } {
  if (!hasFilters(filters)) {
    return { title: "Aún no hay facturas", text: "Cada venta que cobres queda aquí con su número.", clears: false };
  }
  const query = filters.q ? ` que coincidan con «${filters.q}»` : "";
  return { title: "Ninguna factura coincide", text: `No hay facturas${query} con estos filtros.`, clears: true };
}
