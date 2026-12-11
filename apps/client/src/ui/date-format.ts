import { businessDate } from "./business-day";

const BUSINESS_TIME_ZONE = "America/Caracas";
const timeFormat = new Intl.DateTimeFormat("es-VE", {
  hour: "numeric",
  minute: "2-digit",
  timeZone: BUSINESS_TIME_ZONE,
});
const dateFormat = new Intl.DateTimeFormat("es-VE", { day: "numeric", month: "short", timeZone: BUSINESS_TIME_ZONE });
const dateFormatWithYear = new Intl.DateTimeFormat("es-VE", {
  day: "numeric",
  month: "short",
  year: "numeric",
  timeZone: BUSINESS_TIME_ZONE,
});

/**
 * Hora corta en formato `es-VE`: `9:05 a. m.`. Todas las horas se muestran en la hora de Venezuela, la misma con
 * la que el servidor cuenta los días, esté donde esté el dispositivo.
 */
export function formatTime(value: Date): string {
  return timeFormat.format(value);
}

function sameBusinessYear(value: Date, now: Date): boolean {
  return businessDate(value).slice(0, 4) === businessDate(now).slice(0, 4);
}

/** Día y mes (`8 dic`), con el año cuando no es el actual: `8 dic 2025`. */
export function formatDate(value: Date, now: Date = new Date()): string {
  return sameBusinessYear(value, now) ? dateFormat.format(value) : dateFormatWithYear.format(value);
}

/** Hora si es de hoy; si no, día y mes: `9:05 a. m.` o `8 dic`. */
export function formatWhen(value: Date, now: Date): string {
  return businessDate(value) === businessDate(now) ? formatTime(value) : formatDate(value, now);
}

/** Fecha corta con hora: `8 dic, 9:05 a. m.` (con año si no es el actual). */
export function formatDateTime(value: Date, now: Date = new Date()): string {
  return `${formatDate(value, now)}, ${timeFormat.format(value)}`;
}

const fullDateFormat = new Intl.DateTimeFormat("es-VE", {
  day: "2-digit",
  month: "2-digit",
  year: "numeric",
  timeZone: BUSINESS_TIME_ZONE,
});

/** Fecha completa para documentos impresos: `11/12/2026`. */
export function formatFullDate(value: Date): string {
  return fullDateFormat.format(value);
}
