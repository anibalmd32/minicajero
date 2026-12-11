import { onEvent } from "../realtime/bus";
import { lowStockAlert, lowStockAlertsEnabled, lowStockDigest } from "./low-stock-alert";
import { showToast } from "./toast";

const BURST_MS = 500;

type Alert = { product: string; message: string };

let threshold: number | null = null;

/** Umbral de stock bajo del negocio, que la barra lee con la configuración. */
export function setLowStockThreshold(next: number): void {
  threshold = next;
}

/** Junta los avisos que llegan seguidos: uno solo se muestra tal cual; varios, en un resumen. */
function burstCollector(): (alert: Alert) => void {
  let burst: Alert[] = [];
  const flush = () => {
    const alerts = burst;
    burst = [];
    const [only] = alerts;
    if (only === undefined) return;
    const several = new Set(alerts.map((alert) => alert.product)).size > 1;
    showToast(several ? lowStockDigest(alerts.map((alert) => alert.product)) : only.message, "warning");
  };
  return (alert) => {
    burst.push(alert);
    if (burst.length === 1) window.setTimeout(flush, BURST_MS);
  };
}

/** Muestra en cualquier pantalla con barra un aviso cuando un producto baja del umbral o se agota. */
export function mountLowStockNotifier(): void {
  const collect = burstCollector();
  onEvent("settings.changed", (change) => setLowStockThreshold(change.settings.low_stock_threshold));
  onEvent("stock.moved", (moved, meta) => {
    if (!lowStockAlertsEnabled()) return;
    const message = lowStockAlert(moved, threshold, Date.now() - new Date(meta.createdAt).getTime());
    if (message !== null) collect({ product: moved.product_name, message });
  });
}
