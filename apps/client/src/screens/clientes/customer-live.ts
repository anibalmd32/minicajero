import type { EntityChangedPayload } from "../../api/customers";

/** Qué hace la lista ante un evento: nada, volver a leer una fila, fijar su saldo o recargar la página visible. */
export type CustomerLiveAction =
  | { kind: "none" }
  | { kind: "refresh-row"; id: string }
  | { kind: "set-balance"; id: string; balanceUsdCents: number }
  | { kind: "reload" };

/** Lo que la lista sabe de sí misma para decidir. */
export type VisibleCustomers = { ids: ReadonlySet<string>; debtorsOnly: boolean };

const NONE: CustomerLiveAction = { kind: "none" };
const RELOAD: CustomerLiveAction = { kind: "reload" };

/**
 * `customer.changed`: una fila visible editada se vuelve a leer sola; un alta, una baja o un cambio fuera de la
 * página recargan la página visible en silencio para respetar filtros, orden y paginación.
 */
export function customerChangeAction(change: EntityChangedPayload, visible: VisibleCustomers): CustomerLiveAction {
  if (change.action === "updated" && visible.ids.has(change.id)) return { kind: "refresh-row", id: change.id };
  return RELOAD;
}

/**
 * Facturas y abonos traen el saldo nuevo del cliente. Si la fila está a la vista se cambia solo su saldo. Con
 * «Solo deudores», un cliente que queda al día sale de la lista y uno que pasa a deber entra.
 */
export function balanceChangeAction(
  customerId: string | null,
  balanceUsdCents: number | null,
  visible: VisibleCustomers,
): CustomerLiveAction {
  if (customerId === null || balanceUsdCents === null) return NONE;
  const isVisible = visible.ids.has(customerId);
  if (visible.debtorsOnly && isVisible !== balanceUsdCents > 0) return RELOAD;
  return isVisible ? { kind: "set-balance", id: customerId, balanceUsdCents } : NONE;
}

/** Aviso del modal de edición cuando otro dispositivo cambia o borra el mismo cliente; `null` si no le toca. */
export function editNotice(change: EntityChangedPayload, editingId: string | null): string | null {
  if (editingId === null || change.id !== editingId) return null;
  if (change.action === "deleted") return "Otro dispositivo eliminó este cliente. Ya no se puede guardar.";
  if (change.action === "updated") {
    return "Otro dispositivo acaba de cambiar este cliente. Lo que escribiste se mantiene; si guardas, quedan tus datos.";
  }
  return null;
}
