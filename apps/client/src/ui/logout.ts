import { errorMessage } from "../api/api-error";
import { logout } from "../api/auth";
import { LOGIN_PATH } from "../api/login-url";
import { withBusyButton } from "./form/busy-button";
import { showToast } from "./toast";

/**
 * Conecta los botones `data-salir`: cierran la sesión de este dispositivo y llevan a la página de acceso. Si el
 * servidor no confirma el cierre, se queda en la página y lo dice: en la web la sesión seguiría abierta.
 */
export function bindLogoutButtons(): void {
  for (const button of document.querySelectorAll<HTMLButtonElement>("[data-salir]")) {
    button.addEventListener("click", async () => {
      try {
        await withBusyButton(button, logout);
        window.location.replace(LOGIN_PATH);
      } catch (error) {
        showToast(`No se pudo salir. ${errorMessage(error)}`, "error");
      }
    });
  }
}
