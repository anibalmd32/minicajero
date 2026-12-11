import { onEvent } from "../realtime/bus";
import { lowStockAlert, lowStockAlertsEnabled } from "./low-stock-alert";
import { showToast } from "./toast";

let threshold: number | null = null;

/** Umbral de stock bajo del negocio, que la barra lee con la configuración. */
export function setLowStockThreshold(next: number): void {
  threshold = next;
}

/** Muestra en cualquier pantalla con barra un aviso cuando un producto baja del umbral o se agota. */
export function mountLowStockNotifier(): void {
  onEvent("settings.changed", (change) => setLowStockThreshold(change.settings.low_stock_threshold));
  onEvent("stock.moved", (moved, meta) => {
    if (!lowStockAlertsEnabled()) return;
    const message = lowStockAlert(moved, threshold, Date.now() - new Date(meta.createdAt).getTime());
    if (message !== null) showToast(message, "warning");
  });
}
