import { lowStockAlertsEnabled, setLowStockAlertsEnabled } from "../../ui/low-stock-alert";
import { showToast } from "../../ui/toast";

/** Interruptor de los avisos de stock bajo de este dispositivo (se guarda en el propio dispositivo). */
export function mountAlertsToggle(toggle: HTMLInputElement): void {
  toggle.checked = lowStockAlertsEnabled();
  toggle.addEventListener("change", () => {
    setLowStockAlertsEnabled(toggle.checked);
    showToast(toggle.checked ? "Avisos de stock bajo activados" : "Avisos de stock bajo desactivados", "info");
  });
}
