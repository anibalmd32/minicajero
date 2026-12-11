import type { Platform } from "../../api/auth";
import { businessDate } from "../../ui/business-day";
import { formatDate, formatTime } from "../../ui/date-format";

const MINUTE_MS = 60_000;
const NOW_THRESHOLD_MINUTES = 2;
const HOUR_MINUTES = 60;
const DAY_MS = 24 * 60 * MINUTE_MS;

const PLATFORM_LABELS: Record<Platform, string> = { windows: "Windows", android: "Android", web: "Navegador" };

/** Nombre de la plataforma para la lista. */
export function platformLabel(platform: Platform): string {
  return PLATFORM_LABELS[platform];
}

function isYesterday(value: Date, now: Date): boolean {
  return businessDate(value) === businessDate(new Date(now.getTime() - DAY_MS));
}

/**
 * Último uso en palabras: «Ahora», «Hace 12 min», «Hoy, 9:05 a. m.», «Ayer, 8:00 p. m.» o «8 dic». Los días son los
 * del negocio (hora de Venezuela).
 */
export function lastSeenLabel(iso: string, now: Date): string {
  const seen = new Date(iso);
  const minutes = Math.floor((now.getTime() - seen.getTime()) / MINUTE_MS);
  if (minutes < NOW_THRESHOLD_MINUTES) return "Ahora";
  if (minutes < HOUR_MINUTES) return `Hace ${minutes} min`;
  if (businessDate(seen) === businessDate(now)) return `Hoy, ${formatTime(seen)}`;
  if (isYesterday(seen, now)) return `Ayer, ${formatTime(seen)}`;
  return formatDate(seen);
}

/** Cupo usado: «3 de 5». */
export function capacityLabel(used: number, max: number): string {
  return `${used} de ${max}`;
}

/** Indica si ya no cabe otro dispositivo. */
export function isAtCapacity(used: number, max: number): boolean {
  return used >= max;
}
