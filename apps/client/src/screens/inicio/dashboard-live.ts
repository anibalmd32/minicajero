import type { EventType } from "../../realtime/bus";

/**
 * Eventos que cambian las cifras de Inicio: ventas, anulaciones, abonos, stock, productos, clientes, umbral y
 * tasa. Cada uno pide una recarga; las que llegan en 2 s se juntan en una sola.
 */
export const DASHBOARD_EVENTS = [
  "invoice.created",
  "invoice.voided",
  "payment.created",
  "payment.deleted",
  "stock.moved",
  "product.changed",
  "customer.changed",
  "settings.changed",
  "rate.changed",
  "data.imported",
] as const satisfies readonly EventType[];
