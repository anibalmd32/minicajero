import { ApiError, errorMessage } from "../../api/api-error";

const LIMIT_HELP =
  "Para liberar un cupo, abre MiniCajero en otro dispositivo y desvincula uno en Configuración, Dispositivos.";

/** Mensaje de un error de acceso. Si se llegó al límite de dispositivos, explica cómo liberar uno. */
export function accessErrorMessage(error: unknown): string {
  const message = errorMessage(error);
  const isDeviceLimit = error instanceof ApiError && error.status === 409 && /dispositivos vinculados/i.test(message);
  return isDeviceLimit ? `${message}. ${LIMIT_HELP}` : message;
}
