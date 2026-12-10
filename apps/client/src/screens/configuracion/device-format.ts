import type { Platform } from "../../api/auth";
import { formatTime } from "../../ui/date-format";

const MINUTE_MS = 60_000;
const NOW_THRESHOLD_MINUTES = 2;
const HOUR_MINUTES = 60;
const shortDate = new Intl.DateTimeFormat("es-VE", { day: "numeric", month: "short" });

const PLATFORM_LABELS: Record<Platform, string> = { windows: "Windows", android: "Android", web: "Navegador" };

/** Nombre de la plataforma para la lista. */
export function platformLabel(platform: Platform): string {
  return PLATFORM_LABELS[platform];
}

function isYesterday(value: Date, now: Date): boolean {
  const yesterday = new Date(now);
  yesterday.setDate(now.getDate() - 1);
  return value.toDateString() === yesterday.toDateString();
}

/** Último uso en palabras: «Ahora», «Hace 12 min», «Hoy, 9:05 a. m.», «Ayer» o «8 dic». */
export function lastSeenLabel(iso: string, now: Date): string {
  const seen = new Date(iso);
  const minutes = Math.floor((now.getTime() - seen.getTime()) / MINUTE_MS);
  if (minutes < NOW_THRESHOLD_MINUTES) return "Ahora";
  if (minutes < HOUR_MINUTES) return `Hace ${minutes} min`;
  if (seen.toDateString() === now.toDateString()) return `Hoy, ${formatTime(seen)}`;
  if (isYesterday(seen, now)) return "Ayer";
  return shortDate.format(seen);
}

/** Cupo usado: «3 de 5». */
export function capacityLabel(used: number, max: number): string {
  return `${used} de ${max}`;
}

/** Indica si ya no cabe otro dispositivo. */
export function isAtCapacity(used: number, max: number): boolean {
  return used >= max;
}
