import { errorMessage } from "../../api/api-error";
import { currentRate } from "../../ui/money-preferences";
import { showToast } from "../../ui/toast";
import { basisChanges, captureBasis } from "./sale-basis";
import { classifySaleError } from "./sale-conflict";
import { refreshCartProducts, refreshCustomer, refreshRate, refreshSettings } from "./sale-refresh";
import type { SaleScreen } from "./sale-screen";

/** Resultado de tratar un rechazo: seguir en la revisión con avisos, o cerrarla. */
export type ErrorOutcome = { keepOpen: boolean; changes: string[]; message: string | null };

async function reloadBasis(screen: SaleScreen): Promise<string[]> {
  const { cart } = screen.state.sale;
  const before = captureBasis(cart.lines, currentRate(), screen.state.taxPercent);
  await Promise.all([refreshSettings(screen), refreshCartProducts(screen), refreshCustomer(screen), refreshRate()]);
  return basisChanges(before, captureBasis(cart.lines, currentRate(), screen.state.taxPercent), cart.lines);
}

function markLines(screen: SaleScreen, issues: Map<string, string>, message: string): ErrorOutcome {
  for (const [id, issue] of issues) screen.state.marks.serverIssues.set(id, issue);
  screen.render();
  void refreshCartProducts(screen, [...issues.keys()]);
  return { keepOpen: false, changes: [], message };
}

/**
 * Trata el rechazo del cobro. Si cambió un precio, la tasa o el IVA, recarga, explica qué cambió y deja la revisión
 * abierta para confirmar de nuevo: nunca reenvía sola. Stock y productos marcan sus líneas; un cliente borrado se
 * quita; sin tasa, se avisa con el enlace a Configuración.
 */
export async function handleSaleError(screen: SaleScreen, error: unknown): Promise<ErrorOutcome> {
  const conflict = classifySaleError(error, screen.state.sale.cart.lines);
  if (conflict.kind === "stale") {
    const changes = await reloadBasis(screen);
    return { keepOpen: true, changes: changes.length > 0 ? changes : conflict.changes, message: null };
  }
  if (conflict.kind === "lines") return markLines(screen, conflict.issues, errorMessage(error));
  if (conflict.kind === "customer") {
    screen.state.sale.cart.customer = null;
    screen.saved();
    showToast(`${conflict.message}. Elige otro cliente.`, "error");
    return { keepOpen: false, changes: [], message: null };
  }
  if (conflict.kind === "no-rate") void refreshRate();
  return { keepOpen: true, changes: [], message: errorMessage(error) };
}
