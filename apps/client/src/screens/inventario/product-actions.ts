import { ApiError, errorMessage } from "../../api/api-error";
import { deleteProduct, type ProductBody, updateProduct } from "../../api/products";
import { confirmAction } from "../../ui/confirm";
import { withBusyButton } from "../../ui/form/busy-button";
import { productLabel } from "../../ui/product-label";
import { showToast } from "../../ui/toast";

/** Activa o desactiva un producto conservando sus demás datos. Devuelve el producto guardado o `null`. */
export async function setProductActive(product: ProductBody, active: boolean): Promise<ProductBody | null> {
  const input = { code: product.code ?? "", name: product.name, price_usd: product.price_usd_cents / 100, active };
  try {
    const saved = await updateProduct(product.id, input);
    showToast(`${productLabel(product)} ${active ? "activado" : "desactivado"}`);
    return saved;
  } catch (error) {
    showToast(`No se pudo ${active ? "activar" : "desactivar"} el producto. ${errorMessage(error)}`, "error");
    return null;
  }
}

async function offerDeactivation(product: ProductBody, onChanged: (p: ProductBody) => void): Promise<void> {
  const label = productLabel(product);
  if (!product.active) {
    showToast(
      `No se puede eliminar ${label}: tiene ventas o movimientos. Ya está inactivo y no sale en ventas.`,
      "error",
    );
    return;
  }
  const deactivate = await confirmAction({
    title: "No se puede eliminar",
    message: `${label} tiene ventas o movimientos y se conserva para no perder el historial. ¿Lo desactivas para que no salga en nuevas ventas?`,
    confirmText: "Desactivar",
  });
  const saved = deactivate ? await setProductActive(product, false) : null;
  if (saved) onChanged(saved);
}

/**
 * Elimina un producto tras confirmarlo. Si tiene ventas o movimientos ofrece desactivarlo, como 1.x. Devuelve
 * `true` si el producto ya no está.
 */
export async function removeProduct(
  product: ProductBody,
  button: HTMLButtonElement,
  onChanged: (p: ProductBody) => void,
): Promise<boolean> {
  const label = productLabel(product);
  const confirmed = await confirmAction({
    title: `¿Eliminar ${label}?`,
    message: "Se borra del inventario. No se puede deshacer.",
    confirmText: "Eliminar",
    danger: true,
  });
  if (!confirmed) return false;
  try {
    await withBusyButton(button, () => deleteProduct(product.id));
    showToast(`${label} eliminado`);
    return true;
  } catch (error) {
    if (error instanceof ApiError && error.status === 409) await offerDeactivation(product, onChanged);
    else
      showToast(
        error instanceof ApiError && error.status === 404 ? `${label} ya no existe` : errorMessage(error),
        "error",
      );
    return error instanceof ApiError && error.status === 404;
  }
}
