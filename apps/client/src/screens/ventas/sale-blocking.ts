import type { Cart } from "./cart";
import { type LineMarks, lineHasError } from "./line-marks";

/** Lo que decide si se puede cobrar. */
export type ChargeContext = {
  cart: Cart;
  marks: LineMarks;
  rate: number | null;
  taxPercent: number | null;
  settingsFailed: boolean;
  online: boolean;
};

/** Mensaje de sin tasa: no se vende sin ella. */
export const NO_RATE_REASON = "No hay tasa de cambio: fija una tasa manual para poder vender.";

/** Por qué no se puede cobrar todavía, o `null` si se puede. */
export function blockingReason(context: ChargeContext): string | null {
  const { cart } = context;
  if (cart.lines.length === 0) return "Agrega al menos un producto para cobrar.";
  if (cart.lines.some((line) => lineHasError(context.marks, line))) return "Corrige los productos marcados en rojo.";
  if (!context.online) return "Sin conexión. El carrito queda guardado: cobra cuando vuelva la conexión.";
  if (context.rate === null) return NO_RATE_REASON;
  if (context.taxPercent === null) {
    return context.settingsFailed ? "No se pudo cargar el IVA. Revisa la conexión." : "Cargando el IVA…";
  }
  if (cart.payment_type === "credit" && !cart.customer) return "Falta elegir a quién se le fía.";
  return null;
}
