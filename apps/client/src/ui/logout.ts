import { errorMessage } from "../api/api-error";
import { logout } from "../api/auth";
import { LOGIN_PATH } from "../api/login-url";
import { withBusyButton } from "./form/busy-button";
import { showToast } from "./toast";

/** Pausa y reanuda la conexión en vivo: al cerrar la sesión, el servidor la corta como si fuera una revocación. */
export type LivePause = { pause: () => void; resume: () => void };

/**
 * Conecta los botones `data-salir`: cierran la sesión de este dispositivo y llevan a la página de acceso. La
 * conexión en vivo se pausa antes, para que su cierre no se lea como «desvinculado». Si el servidor no confirma
 * el cierre, se queda en la página, reanuda la conexión y lo dice: en la web la sesión seguiría abierta.
 */
export function bindLogoutButtons(live: LivePause): void {
  for (const button of document.querySelectorAll<HTMLButtonElement>("[data-salir]")) {
    button.addEventListener("click", async () => {
      live.pause();
      try {
        await withBusyButton(button, logout);
        window.location.replace(LOGIN_PATH);
      } catch (error) {
        live.resume();
        showToast(`No se pudo salir. ${errorMessage(error)}`, "error");
      }
    });
  }
}
