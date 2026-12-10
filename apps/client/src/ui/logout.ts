import { logout } from "../api/auth";
import { LOGIN_PATH } from "../api/login-url";
import { withBusyButton } from "./form/busy-button";

/** Conecta los botones `data-salir`: cierran la sesión de este dispositivo y llevan a la página de acceso. */
export function bindLogoutButtons(): void {
  for (const button of document.querySelectorAll<HTMLButtonElement>("[data-salir]")) {
    button.addEventListener("click", async () => {
      await withBusyButton(button, () => logout().catch(() => undefined));
      window.location.replace(LOGIN_PATH);
    });
  }
}
