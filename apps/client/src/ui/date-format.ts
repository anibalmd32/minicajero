const timeFormat = new Intl.DateTimeFormat("es-VE", { hour: "numeric", minute: "2-digit" });
const dateFormat = new Intl.DateTimeFormat("es-VE", { day: "numeric", month: "short" });

/** Hora corta en formato `es-VE`: `9:05 a. m.`. */
export function formatTime(value: Date): string {
  return timeFormat.format(value);
}

/** Hora si es de hoy; si no, día y mes: `9:05 a. m.` o `8 dic`. */
export function formatWhen(value: Date, now: Date): string {
  return value.toDateString() === now.toDateString() ? formatTime(value) : dateFormat.format(value);
}

/** Fecha corta con hora: `8 dic, 9:05 a. m.`. */
export function formatDateTime(value: Date): string {
  return `${dateFormat.format(value)}, ${timeFormat.format(value)}`;
}
