import { ApiError, errorMessage } from "../../api/api-error";
import { deletePayment } from "../../api/payments";
import { confirmAction } from "../../ui/confirm";
import { withBusyButton } from "../../ui/form/busy-button";
import { showToast } from "../../ui/toast";

/** Revierte un abono tras confirmarlo. Devuelve `true` si ya no está (revertido ahora o antes en otro dispositivo). */
export async function revertPayment(paymentId: string, button: HTMLButtonElement): Promise<boolean> {
  const ok = await confirmAction({
    title: "¿Revertir este abono?",
    message:
      "El monto vuelve a la deuda del cliente y su factura queda pendiente de nuevo. Úsalo solo si se registró por error.",
    confirmText: "Revertir abono",
    danger: true,
  });
  if (!ok) return false;
  try {
    await withBusyButton(button, () => deletePayment(paymentId));
    showToast("Abono revertido. La deuda volvió a subir.");
    return true;
  } catch (error) {
    const gone = error instanceof ApiError && error.status === 404;
    showToast(
      gone ? "Ese abono ya se había revertido." : `No se pudo revertir el abono. ${errorMessage(error)}`,
      "error",
    );
    return gone;
  }
}
