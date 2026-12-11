import { getHealth } from "../../api/health";
import { setText } from "../../ui/dom";

/** Sección «Acerca de»: versión de la app y del servidor. */
export function mountAboutPanel(panel: HTMLElement): void {
  void getHealth().then(
    (health) => setText(panel, "[data-version-servidor]", health.version),
    () => setText(panel, "[data-version-servidor]", "Sin conexión"),
  );
}
