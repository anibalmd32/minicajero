import type { ProductBody } from "../../api/products";
import type { InventoryElements } from "./elements";
import { removeProduct, setProductActive } from "./product-actions";
import type { FiltersBar } from "./product-filters-bar";
import type { ProductForm } from "./product-form";
import type { ProductList } from "./product-list";
import type { StockDialog } from "./stock-dialog";
import type { StockHistory } from "./stock-history";

/** Partes de la pantalla que usan las acciones de cada fila. */
export type RowTargets = {
  elements: InventoryElements;
  list: ProductList;
  form: ProductForm;
  stock: StockDialog;
  history: StockHistory;
  filters: FiltersBar;
};

async function toggleActive(targets: RowTargets, product: ProductBody, toggle: HTMLInputElement): Promise<void> {
  toggle.disabled = true;
  const saved = await setProductActive(product, toggle.checked);
  toggle.disabled = false;
  if (saved) targets.list.replace(saved);
  else toggle.checked = product.active;
}

async function remove(targets: RowTargets, product: ProductBody, button: HTMLButtonElement): Promise<void> {
  const removed = await removeProduct(product, button, (saved) => targets.list.replace(saved));
  if (!removed) {
    button.focus();
    return;
  }
  await targets.list.reload();
  targets.elements.newButton.focus();
}

function runAction(targets: RowTargets, control: HTMLElement, product: ProductBody): void {
  const action = control.dataset.accion;
  if (action === "ajustar") targets.stock.open(product);
  if (action === "historial") targets.history.open(product);
  if (action === "editar") targets.form.open(product);
  if (action === "eliminar" && control instanceof HTMLButtonElement) void remove(targets, product, control);
}

function emptyAction(targets: RowTargets): void {
  const does = targets.elements.emptyAction.dataset.hace;
  if (does === "create") targets.form.open();
  else void targets.filters.set({ q: does === "clear" ? "" : targets.filters.current().q, filter: "all" });
}

/** Conecta los botones de cada fila, el interruptor «Activo», «Nuevo producto» y el botón del estado vacío. */
export function bindRowActions(targets: RowTargets): void {
  const { elements, list } = targets;
  elements.list.addEventListener("click", (event) => {
    const control = event.target instanceof Element ? event.target.closest<HTMLElement>("button[data-accion]") : null;
    const product = list.find(control?.dataset.id ?? "");
    if (control && product) runAction(targets, control, product);
  });
  elements.list.addEventListener("change", (event) => {
    const toggle =
      event.target instanceof HTMLInputElement && event.target.dataset.accion === "activo" ? event.target : null;
    const product = list.find(toggle?.dataset.id ?? "");
    if (toggle && product) void toggleActive(targets, product, toggle);
  });
  elements.newButton.addEventListener("click", () => targets.form.open());
  elements.emptyAction.addEventListener("click", () => emptyAction(targets));
}
