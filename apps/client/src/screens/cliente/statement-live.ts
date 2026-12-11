import type { EventType, PayloadOf } from "../../realtime/bus";

/** Eventos que pueden cambiar el estado de cuenta de un cliente. */
export const STATEMENT_EVENTS = [
  "invoice.created",
  "invoice.voided",
  "payment.created",
  "payment.deleted",
  "customer.changed",
] as const satisfies readonly EventType[];

type StatementEvent = (typeof STATEMENT_EVENTS)[number];

/** Indica si el evento toca al cliente a la vista: sus facturas, sus abonos o sus datos. */
export function touchesCustomer<T extends StatementEvent>(type: T, payload: PayloadOf<T>, customerId: string): boolean {
  if (type === "customer.changed") return (payload as PayloadOf<"customer.changed">).id === customerId;
  return (payload as { customer_id: string | null }).customer_id === customerId;
}
