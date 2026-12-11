import { ApiError } from "../../api/api-error";
import { getProductByCode, type ProductBody } from "../../api/products";
import { formatInteger } from "../../ui/number-input";
import { productLabel } from "../../ui/product-label";
import { showToast } from "../../ui/toast";
import type { InventoryElements } from "./elements";
import type { FiltersBar } from "./product-filters-bar";
import type { ProductForm } from "./product-form";
import type { ProductList } from "./product-list";

/** Lo que necesita el escáner de la pantalla. */
export type ScanTargets = {
  elements: InventoryElements;
  filters: FiltersBar;
  list: ProductList;
  form: ProductForm;
};

async function findByCode(code: string): Promise<ProductBody | null> {
  try {
    return await getProductByCode(code);
  } catch (error) {
    if (error instanceof ApiError && error.status === 404) return null;
    throw error;
  }
}

/**
 * Muestra el producto en la lista y lo resalta. El foco se queda en la búsqueda con su texto seleccionado: un
 * lector USB escribe donde está el foco, así la lectura siguiente busca otro producto en vez de caer en un botón o
 * en el campo de cantidad del ajuste.
 */
async function showProduct(targets: ScanTargets, product: ProductBody): Promise<void> {
  await targets.filters.set({ q: product.code ?? product.name, filter: "all" });
  targets.list.highlight(product.id);
  targets.elements.searchInput.focus({ preventScroll: true });
  targets.elements.searchInput.select();
  showToast(`Encontrado: ${productLabel(product)} · stock ${formatInteger(product.stock)}`, "info");
}

/**
 * Enter en la búsqueda (lector USB): si el texto es el código exacto de un producto, lo muestra y lo resalta; si
 * no, busca como siempre.
 */
export async function searchExactCode(targets: ScanTargets, q: string): Promise<void> {
  const product = q === "" ? null : await findByCode(q).catch(() => null);
  if (product) await showProduct(targets, product);
  else await targets.filters.set({ q, filter: targets.filters.current().filter });
}

/**
 * Punto de entrada del escáner de Android (T-061). Con el modal de producto abierto rellena el código; con el de
 * ajuste abierto pide terminarlo; si no, busca el producto y lo resalta o abre «Nuevo producto» con el código.
 */
export async function onScannedCode(targets: ScanTargets, code: string): Promise<void> {
  const normalized = code.trim().toUpperCase();
  if (normalized === "") return;
  if (targets.elements.productDialog.open) return targets.form.fillCode(normalized);
  if (targets.elements.stockDialog.open) {
    showToast("Termina el ajuste de stock antes de escanear", "warning");
    return;
  }
  const product = await findByCode(normalized).catch(() => undefined);
  if (product === undefined) showToast("No se pudo buscar el producto. Inténtalo de nuevo", "error");
  else if (product) await showProduct(targets, product);
  else targets.form.open(undefined, normalized);
}
