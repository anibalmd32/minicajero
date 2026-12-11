import { businessDate } from "./business-day";

const BUSINESS_TIME_ZONE = "America/Caracas";
const timeFormat = new Intl.DateTimeFormat("es-VE", {
  hour: "numeric",
  minute: "2-digit",
  timeZone: BUSINESS_TIME_ZONE,
});
const dateFormat = new Intl.DateTimeFormat("es-VE", { day: "numeric", month: "short", timeZone: BUSINESS_TIME_ZONE });

/**
 * Hora corta en formato `es-VE`: `9:05 a. m.`. Todas las horas se muestran en la hora de Venezuela, la misma con
 * la que el servidor cuenta los días, esté donde esté el dispositivo.
 */
export function formatTime(value: Date): string {
  return timeFormat.format(value);
}

/** Día y mes: `8 dic`. */
export function formatDate(value: Date): string {
  return dateFormat.format(value);
}

/** Hora si es de hoy; si no, día y mes: `9:05 a. m.` o `8 dic`. */
export function formatWhen(value: Date, now: Date): string {
  return businessDate(value) === businessDate(now) ? formatTime(value) : dateFormat.format(value);
}

/** Fecha corta con hora: `8 dic, 9:05 a. m.`. */
export function formatDateTime(value: Date): string {
  return `${dateFormat.format(value)}, ${timeFormat.format(value)}`;
}
