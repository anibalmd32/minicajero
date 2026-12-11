import type { ProductBody } from "../../api/generated/ProductBody";
import { cloneTemplate, setText } from "../../ui/dom";
import { setMoney } from "../../ui/money-slot";
import { formatInteger } from "../../ui/number-input";
import { quantityInCart } from "./cart";
import type { SaleScreen } from "./sale-screen";

/** Vista de la zona de resultados. */
export type ResultsView = "loading" | "error" | "empty" | "ready";

function stockText(product: ProductBody, inCart: number): string {
  if (product.stock <= 0) return " · sin stock";
  const cart = inCart > 0 ? ` · ${formatInteger(inCart)} en la venta` : "";
  return ` · stock ${formatInteger(product.stock)}${cart}`;
}

function resultRow(screen: SaleScreen, product: ProductBody, index: number): HTMLDivElement {
  const inCart = quantityInCart(screen.state.sale.cart, product.id);
  const row = cloneTemplate(screen.elements.resultTemplate, HTMLDivElement);
  row.id = `venta-resultado-${index}`;
  row.dataset.index = String(index);
  row.dataset.id = product.id;
  setText(row, "[data-nombre]", product.name);
  setText(row, "[data-codigo]", product.code ?? "Sin código");
  setText(row, "[data-stock]", stockText(product, inCart));
  setMoney(row, product.price_usd_cents);
  row.setAttribute("aria-selected", String(index === screen.state.activeIndex));
  row.setAttribute("aria-disabled", String(product.stock <= 0 || inCart >= product.stock));
  return row;
}

/** Muestra un solo bloque de la zona de resultados. */
export function showResultsView(screen: SaleScreen, view: ResultsView): void {
  const zone = screen.elements.resultsZone;
  zone.dataset.state = view;
  zone.setAttribute("aria-busy", String(view === "loading"));
  for (const block of zone.querySelectorAll<HTMLElement>("[data-zona]")) {
    block.classList.toggle("hidden", block.dataset.zona !== view);
  }
}

function renderEmpty(screen: SaleScreen): void {
  const query = screen.state.resultsQuery ?? "";
  const zone = screen.elements.resultsZone;
  setText(zone, "[data-vacio-titulo]", query === "" ? "Aún no hay productos activos" : "Ningún producto coincide");
  const text =
    query === ""
      ? "Registra tus productos en Inventario para venderlos."
      : `No hay productos activos que coincidan con «${query}».`;
  setText(zone, "[data-vacio-texto]", text);
  zone.querySelector("[data-vacio-enlace]")?.classList.toggle("hidden", query !== "");
}

/** Pinta los resultados con su stock y lo que ya está en la venta. */
export function renderResults(screen: SaleScreen): void {
  const total = screen.state.resultsTotal;
  const { results, resultsMore, searchInput } = screen.elements;
  const products = screen.state.results;
  results.replaceChildren(...products.map((product, index) => resultRow(screen, product, index)));
  const active = screen.state.activeIndex;
  if (active >= 0 && active < products.length)
    searchInput.setAttribute("aria-activedescendant", `venta-resultado-${active}`);
  else searchInput.removeAttribute("aria-activedescendant");
  resultsMore.textContent = `Se muestran ${formatInteger(products.length)} de ${formatInteger(total)}. Escribe más para afinar.`;
  resultsMore.classList.toggle("hidden", total <= products.length);
  if (products.length === 0) renderEmpty(screen);
  showResultsView(screen, products.length === 0 ? "empty" : "ready");
}
