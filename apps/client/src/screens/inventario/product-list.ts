import { listProducts, type ProductBody } from "../../api/products";
import { keyedElement, replaceKeyed, setText } from "../../ui/dom";
import { flash } from "../../ui/flash";
import { createList, type ListController } from "../../ui/list";
import type { InventoryElements } from "./elements";
import { filterFlags, lowStockRule, type ProductFilters, productEmptyState } from "./product-filters";
import type { VisibleProducts } from "./product-live";
import { fillStock, productCard, productRow } from "./product-row";

const PAGE_SIZE = 20;

/** Listado de productos con su página visible, para cambiar filas sin recargar. */
export type ProductList = ListController & {
  find: (id: string) => ProductBody | undefined;
  visible: () => VisibleProducts;
  replace: (product: ProductBody) => void;
  setStock: (id: string, stock: number, lowStock: boolean) => void;
  highlight: (id: string) => void;
};

function renderEmpty(elements: InventoryElements, filters: ProductFilters, threshold: number): void {
  const empty = productEmptyState(filters, threshold);
  setText(elements.list, "[data-empty-title]", empty.title);
  setText(elements.list, "[data-empty-text]", empty.text);
  elements.emptyAction.textContent = empty.action;
  elements.emptyAction.dataset.hace = empty.does;
}

function rowsOf(elements: InventoryElements, id: string): HTMLElement[] {
  return [keyedElement(elements.rows, id), keyedElement(elements.cards, id)].filter(
    (e): e is HTMLElement => e !== null,
  );
}

function highlightRow(elements: InventoryElements, id: string): void {
  for (const element of rowsOf(elements, id)) flash(element);
  const shown = rowsOf(elements, id).find((element) => element.offsetParent !== null);
  shown?.scrollIntoView({ block: "center" });
  shown?.querySelector<HTMLElement>('[data-accion="ajustar"]')?.focus({ preventScroll: true });
}

function productRows(elements: InventoryElements) {
  const items = new Map<string, ProductBody>();
  const render = (products: ProductBody[]) => {
    items.clear();
    for (const product of products) items.set(product.id, product);
    elements.rows.replaceChildren(...products.map((p) => productRow(elements.rowTemplate, p)));
    elements.cards.replaceChildren(...products.map((p) => productCard(elements.cardTemplate, p)));
  };
  const replace = (product: ProductBody) => {
    if (!items.has(product.id)) return;
    items.set(product.id, product);
    replaceKeyed(elements.rows, product.id, productRow(elements.rowTemplate, product));
    replaceKeyed(elements.cards, product.id, productCard(elements.cardTemplate, product));
  };
  const setStock = (id: string, stock: number, lowStock: boolean) => {
    const product = items.get(id);
    if (!product || (product.stock === stock && product.low_stock === lowStock)) return;
    items.set(id, { ...product, stock, low_stock: lowStock });
    for (const element of rowsOf(elements, id)) {
      fillStock(element, { stock, low_stock: lowStock });
      flash(element);
    }
  };
  return { items, render, replace, setStock, highlight: (id: string) => highlightRow(elements, id) };
}

/** Monta el listado. `filters` da la búsqueda y el filtro vigentes en cada carga. */
export function createProductList(elements: InventoryElements, filters: () => ProductFilters): ProductList {
  const rows = productRows(elements);
  let threshold = 0;
  const load = async (offset: number) => {
    const current = filters();
    const page = await listProducts({ q: current.q, ...filterFlags(current.filter), limit: PAGE_SIZE, offset });
    threshold = page.low_stock_threshold;
    elements.threshold.textContent = `Stock bajo: ${lowStockRule(threshold)}.`;
    renderEmpty(elements, current, threshold);
    return page;
  };
  const noun = { one: "producto", other: "productos" };
  const list = createList<ProductBody>({ root: elements.list, noun, load, render: rows.render });
  const visible = (): VisibleProducts => ({
    ids: new Set(rows.items.keys()),
    filter: filters().filter,
    threshold,
    isActive: (id) => rows.items.get(id)?.active ?? true,
  });
  const { replace, setStock, highlight } = rows;
  return { ...list, find: (id) => rows.items.get(id), visible, replace, setStock, highlight };
}
