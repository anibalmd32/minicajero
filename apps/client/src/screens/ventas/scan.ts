import { ApiError } from "../../api/api-error";
import { getProductByCode } from "../../api/products";
import { addToCart } from "./cart-add";
import type { SaleScreen } from "./sale-screen";

/**
 * Punto de entrada del escáner de Android (T-061): busca el código exacto y lo agrega a la venta, como `addProduct`
 * de 1.x. Con la revisión del cobro abierta no agrega nada. El foco vuelve a la búsqueda.
 */
export async function onScannedCode(screen: SaleScreen, code: string): Promise<void> {
  const normalized = code.trim().toUpperCase();
  if (normalized === "") return;
  if (screen.elements.dialog.open) {
    screen.status("Termina el cobro antes de escanear otro producto.", "warning");
    return;
  }
  try {
    addToCart(screen, await getProductByCode(normalized));
  } catch (error) {
    const missing = error instanceof ApiError && error.status === 404;
    screen.status(
      missing
        ? `No hay ningún producto con el código ${normalized}.`
        : "No se pudo buscar el producto. Inténtalo de nuevo.",
      "error",
    );
  }
  screen.elements.searchInput.focus({ preventScroll: true });
}
