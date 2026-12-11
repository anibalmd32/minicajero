const AMBIGUOUS_THOUSANDS = /^\d{1,3}(\.\d{3})+$/;
const integerFormat = new Intl.NumberFormat("es-VE", { maximumFractionDigits: 0, useGrouping: "always" });
const centsInputFormat = new Intl.NumberFormat("es-VE", {
  minimumFractionDigits: 2,
  maximumFractionDigits: 2,
  useGrouping: false,
});

/**
 * Número escrito por el usuario, como 1.x: coma o punto decimal (`16,5`, `16.5`) y miles con punto si hay coma
 * (`1.234,5`). `null` si está vacío y `NaN` si no es un número.
 */
export function parseDecimalInput(text: string): number | null {
  const compact = text.trim().replace(/\s+/g, "");
  if (compact === "") return null;
  const normalized = compact.includes(",") ? compact.replace(/\./g, "").replace(",", ".") : compact;
  return /^-?(\d+\.?\d*|\.\d+)$/.test(normalized) ? Number(normalized) : Number.NaN;
}

/** Indica si el texto solo usa puntos en grupos de tres (`1.050`): puede ser miles o decimales. */
export function isAmbiguousThousands(text: string): boolean {
  return AMBIGUOUS_THOUSANDS.test(text.replace(/\s+/g, ""));
}

/** Entero escrito por el usuario, con puntos de miles (`1.250`). `null` si está vacío y `NaN` si no es entero. */
export function parseIntegerInput(text: string): number | null {
  const compact = text.trim().replace(/\s+/g, "");
  if (compact === "") return null;
  const digits = AMBIGUOUS_THOUSANDS.test(compact) ? compact.replace(/\./g, "") : compact;
  return /^-?\d+$/.test(digits) ? Number(digits) : Number.NaN;
}

/** Valor para la API: el número si se entendió, el texto si no (el servidor explica el error) o `null` si está vacío. */
export function numberForRequest(parsed: number | null, text: string): number | string | null {
  return parsed !== null && Number.isNaN(parsed) ? text : parsed;
}

/** Cantidad de decimales de un número: `12.5` → 1. */
export function countDecimals(value: number): number {
  const [, decimals = ""] = String(value).split(".");
  return decimals.length;
}

/** Entero con separador de miles: `1.250`. */
export function formatInteger(value: number): string {
  return Number.isFinite(value) ? integerFormat.format(value) : "—";
}

/** Centavos a monto editable: `1050` → `10,50`. */
export function formatCentsInput(cents: number): string {
  return Number.isFinite(cents) ? centsInputFormat.format(cents / 100) : "";
}

/** `1 unidad` o `12 unidades`. */
export function unitsLabel(count: number): string {
  return `${formatInteger(count)} ${Math.abs(count) === 1 ? "unidad" : "unidades"}`;
}
