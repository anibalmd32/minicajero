import type { SettingsBody, SettingsChange } from "../../api/settings";
import type { FormValues } from "../../ui/form/form-values";
import { numberForRequest, parseDecimalInput, parseIntegerInput } from "../../ui/number-input";

/** Campos de la sección «Negocio». */
export const BUSINESS_FIELDS = ["business_name", "business_rif", "business_address", "business_phone"] as const;

/** Campos de la sección «Ventas». */
export const SALES_FIELDS = ["iva_percent", "display_currency", "low_stock_threshold"] as const;

/** Campo de la configuración. */
export type SettingsField = keyof SettingsBody;

const decimalFormat = new Intl.NumberFormat("es-VE", { maximumFractionDigits: 2, useGrouping: false });

/** Texto con que se muestra un campo en el formulario: el IVA con coma decimal (`12,75`). */
export function settingsFieldText(settings: SettingsBody, field: SettingsField): string {
  const value = settings[field];
  if (field === "iva_percent" && typeof value === "number") return decimalFormat.format(value);
  return String(value);
}

function fieldValue(field: SettingsField, text: string): string | number | null {
  if (field === "iva_percent") return numberForRequest(parseDecimalInput(text), text);
  if (field === "low_stock_threshold") return numberForRequest(parseIntegerInput(text), text);
  return text;
}

/** Cuerpo de `PUT /settings` con los campos indicados, tal como se escribieron (el servidor los valida). */
export function settingsChange(values: FormValues, fields: readonly SettingsField[]): SettingsChange {
  const change: SettingsChange = {};
  for (const field of fields) change[field] = fieldValue(field, values[field] ?? "");
  return change;
}

/** Campos que llegan cambiados de otro dispositivo y se pueden mostrar: los que el usuario no está editando. */
export function fieldsToRefresh(changed: readonly string[], editing: ReadonlySet<string>): SettingsField[] {
  const known = new Set<string>([...BUSINESS_FIELDS, ...SALES_FIELDS]);
  return changed.filter((field): field is SettingsField => known.has(field) && !editing.has(field));
}
