import { ApiError, errorMessage } from "../../api/api-error";
import { type CustomerBody, deleteCustomer } from "../../api/customers";
import { confirmAction } from "../../ui/confirm";
import { withBusyButton } from "../../ui/form/busy-button";
import { showToast } from "../../ui/toast";
import { customerFullName, owes } from "./customer-format";

const KEPT_FOR_HISTORY = "Los clientes con facturas se conservan para no perder su historial.";

function removalError(error: unknown, name: string): string {
  if (error instanceof ApiError && error.status === 409) return `${error.message}. ${KEPT_FOR_HISTORY}`;
  if (error instanceof ApiError && error.status === 404) return `${name} ya no existe`;
  return `No se pudo eliminar el cliente. ${errorMessage(error)}`;
}

function confirmRemoval(customer: CustomerBody, name: string): Promise<boolean> {
  return confirmAction({
    title: `¿Eliminar a ${name}?`,
    message: `Se borra ${customer.document} de tus clientes. No se puede deshacer.`,
    confirmText: "Eliminar",
    danger: true,
  });
}

/**
 * Elimina un cliente tras confirmarlo. Con saldo pendiente no lo intenta, como 1.x. Devuelve `true` si el cliente
 * ya no está (eliminado ahora o antes por otro dispositivo).
 */
export async function removeCustomer(customer: CustomerBody, button: HTMLButtonElement): Promise<boolean> {
  const name = customerFullName(customer);
  if (owes(customer)) {
    showToast(`No se puede eliminar a ${name} porque tiene saldo pendiente. ${KEPT_FOR_HISTORY}`, "error");
    return false;
  }
  if (!(await confirmRemoval(customer, name))) return false;
  try {
    await withBusyButton(button, () => deleteCustomer(customer.id));
    showToast(`${name} eliminado`);
    return true;
  } catch (error) {
    showToast(removalError(error, name), "error");
    return error instanceof ApiError && error.status === 404;
  }
}
