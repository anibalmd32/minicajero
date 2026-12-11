import { ApiError } from "../../api/api-error";
import { getProductByCode } from "../../api/products";
import type { ScanOutcome } from "../../ui/scan/scan-queue";
import { quantityInCart } from "./cart/cart-lines";
import { addToCart } from "./cart-add";
import type { SaleScreen } from "./sale-screen";
import { pendingState } from "./sale-store";
import { addOutcome, notFoundOutcome, scanBlockedOutcome } from "./scan-outcome";

const LOOKUP_FAILED: ScanOutcome = { status: "error", message: "No se pudo buscar el producto. Inténtalo de nuevo." };

async function addScanned(screen: SaleScreen, code: string): Promise<ScanOutcome> {
  try {
    const product = await getProductByCode(code);
    const blocked = scanBlockedOutcome(screen.elements.dialog.open, pendingState(screen.state.sale, Date.now()));
    if (blocked) return blocked;
    const result = addToCart(screen, product);
    return addOutcome(product, result, quantityInCart(screen.state.sale.cart, product.id));
  } catch (error) {
    const missing = error instanceof ApiError && error.status === 404;
    return missing ? notFoundOutcome(code) : LOOKUP_FAILED;
  }
}

/**
 * Punto de entrada del escáner de Android: busca el código exacto y lo agrega a la venta, como `addProduct` de 1.x.
 * Nunca cobra. Con la revisión del cobro abierta o un cobro sin confirmar no toca la venta, ni siquiera si la
 * situación cambia mientras se busca el producto.
 */
export async function onScannedCode(screen: SaleScreen, code: string): Promise<ScanOutcome> {
  const normalized = code.trim().toUpperCase();
  const blocked = scanBlockedOutcome(screen.elements.dialog.open, pendingState(screen.state.sale, Date.now()));
  const outcome = normalized === "" ? notFoundOutcome(code) : (blocked ?? (await addScanned(screen, normalized)));
  if (outcome.status !== "added") screen.status(outcome.message, outcome.status === "error" ? "error" : "warning");
  screen.elements.searchInput.focus({ preventScroll: true });
  return outcome;
}
