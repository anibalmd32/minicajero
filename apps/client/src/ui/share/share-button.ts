import { canShare, shareText } from "../../platform/share";
import { withBusyButton } from "../form/busy-button";
import { showToast } from "../toast";

/**
 * Conecta un botón «Compartir»: solo aparece en Android y abre la hoja del sistema con el texto que arma `build`.
 * Si no hay texto todavía (la página no terminó de cargar), no hace nada.
 */
export function bindShareButton(button: HTMLButtonElement, build: () => Promise<string | null>): void {
  if (!canShare()) return;
  button.classList.remove("hidden");
  button.addEventListener("click", () =>
    withBusyButton(button, async () => {
      const text = await build();
      if (text) await shareText(text);
    }).catch(() => showToast("No se pudo abrir la hoja de compartir. Inténtalo de nuevo.", "error")),
  );
}
