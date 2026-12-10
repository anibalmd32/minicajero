import { errorMessage } from "../../api/api";
import { getSession } from "../../api/auth";

/** Consulta `/auth/session` y escribe el resultado en `output`. */
export function bindSessionProbe(button: HTMLButtonElement, output: HTMLElement): void {
  button.addEventListener("click", async () => {
    button.disabled = true;
    try {
      const session = await getSession();
      output.textContent = `Sesión de ${session.business.name} en «${session.device.name}» (${session.device.platform})`;
    } catch (error) {
      output.textContent = errorMessage(error);
    } finally {
      button.disabled = false;
    }
  });
}
