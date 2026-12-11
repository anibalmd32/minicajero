import type { DailySales } from "../../api/generated/DailySales";
import type { Dashboard } from "../../api/generated/Dashboard";
import { formatInteger } from "../../ui/number-input";

const LOCALE = "es-VE";
const MIN_BAR_PERCENT = 3;
const weekdayFormat = new Intl.DateTimeFormat(LOCALE, { weekday: "short", timeZone: "UTC" });
const monthFormat = new Intl.DateTimeFormat(LOCALE, { month: "long", timeZone: "UTC" });
const longDateFormat = new Intl.DateTimeFormat(LOCALE, {
  weekday: "long",
  day: "numeric",
  month: "long",
  timeZone: "UTC",
});

/** Día local `AAAA-MM-DD` como fecha para darle formato. */
export function localDate(date: string): Date {
  return new Date(`${date}T00:00:00.000Z`);
}

function capitalize(text: string): string {
  return text.charAt(0).toLocaleUpperCase(LOCALE) + text.slice(1);
}

/** `1 factura` o `12 facturas`. */
export function plural(count: number, one: string, other: string): string {
  return `${formatInteger(count)} ${count === 1 ? one : other}`;
}

/** Facturas de un rango de días. */
export function invoicesUrl(from: string, to: string): string {
  return `/facturas?${new URLSearchParams({ desde: from, hasta: to }).toString()}`;
}

/** Fecha de hoy en palabras: «Viernes, 11 de diciembre». */
export function todayText(today: string): string {
  return capitalize(longDateFormat.format(localDate(today)));
}

/** Detalle de «Ventas de hoy». */
export function todayMeta(invoices: number): string {
  return invoices === 0 ? "Sin ventas todavía" : plural(invoices, "factura", "facturas");
}

/** Detalle de «Este mes». */
export function monthMeta(data: Pick<Dashboard, "today" | "sales_month">): string {
  return `${plural(data.sales_month.invoices, "factura", "facturas")} en ${monthFormat.format(localDate(data.today))}`;
}

/** Detalle de «Te deben». */
export function debtMeta(receivables: Dashboard["receivables"]): string {
  if (receivables.debtors === 0) return "Nadie te debe";
  const pending = plural(receivables.pending_invoices, "factura pendiente", "facturas pendientes");
  return `${plural(receivables.debtors, "cliente", "clientes")} · ${pending}`;
}

/** Cifra, texto y detalle de «Stock bajo», como 1.x. */
export function stockView(stock: Dashboard["stock"]): { value: string; text: string; meta: string } {
  const units = plural(stock.threshold, "unidad", "unidades");
  if (stock.low_stock === 0) return { value: "0", text: "Todo bien surtido", meta: `Aviso con ${units} o menos` };
  return {
    value: formatInteger(stock.low_stock),
    text: `${stock.low_stock === 1 ? "producto" : "productos"} con ${units} o menos`,
    meta: stock.out_of_stock === 0 ? "Ninguno agotado" : plural(stock.out_of_stock, "agotado", "agotados"),
  };
}

/** Alto de la barra de un día (porcentaje del mayor), con un mínimo visible si vendió algo. */
export function barPercent(value: number, max: number): number {
  if (value <= 0 || max <= 0) return 0;
  return Math.max(MIN_BAR_PERCENT, Math.round((value / max) * 100));
}

/** Nombre corto del día en la gráfica: «Hoy», «Lun». */
export function dayLabel(day: DailySales, today: string): string {
  return day.date === today ? "Hoy" : capitalize(weekdayFormat.format(localDate(day.date)).replace(".", ""));
}
