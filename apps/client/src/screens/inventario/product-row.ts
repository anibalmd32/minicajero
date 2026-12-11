import type { ProductBody } from "../../api/products";
import { cloneTemplate, setText } from "../../ui/dom";
import { renderMoney } from "../../ui/money-render";
import { formatInteger } from "../../ui/number-input";

/** Nombre con código: `Arroz 1 kg (ARZ-1)`. */
export function productLabel(product: Pick<ProductBody, "code" | "name">): string {
  return product.code ? `${product.name} (${product.code})` : product.name;
}

const BADGES = {
  out: { className: "badge badge-error font-bold", status: "Sin stock" },
  low: { className: "badge badge-soft badge-warning font-bold text-amber-text", status: "Stock bajo" },
  ok: { className: "font-semibold tabular-nums", status: "" },
};

/** Pinta el stock con su insignia: roja sin stock y ámbar con stock bajo. */
export function fillStock(element: HTMLElement, product: Pick<ProductBody, "stock" | "low_stock">): void {
  const level = product.stock === 0 ? "out" : product.low_stock ? "low" : "ok";
  const badge = BADGES[level];
  for (const stock of element.querySelectorAll<HTMLElement>("[data-stock]")) {
    stock.className = `${badge.className} tabular-nums`;
    const status = document.createElement("span");
    status.className = "sr-only";
    status.textContent = level === "ok" ? "" : `, ${badge.status.toLowerCase()}`;
    stock.replaceChildren(formatInteger(product.stock), status);
    stock.title = badge.status;
  }
}

function fillActions(element: HTMLElement, product: ProductBody): void {
  for (const control of element.querySelectorAll<HTMLElement>("[data-accion]")) {
    control.dataset.id = product.id;
    const verb = control instanceof HTMLInputElement ? "Activo" : (control.textContent?.trim() ?? "");
    control.setAttribute("aria-label", `${verb}: ${product.name}`);
    if (control instanceof HTMLInputElement) control.checked = product.active;
  }
}

function fill<T extends HTMLElement>(element: T, product: ProductBody): T {
  element.dataset.id = product.id;
  element.classList.toggle("opacity-70", !product.active);
  setText(element, "[data-nombre]", product.name);
  setText(element, "[data-codigo]", product.code ?? "—");
  setText(
    element,
    "[data-meta]",
    [product.code ?? "Sin código", product.active ? "" : "Inactivo"].filter(Boolean).join(" · "),
  );
  for (const money of element.querySelectorAll<HTMLElement>("[data-money]")) {
    money.dataset.usdCents = String(product.price_usd_cents);
  }
  renderMoney(element);
  fillStock(element, product);
  fillActions(element, product);
  return element;
}

/** Fila de la tabla de escritorio. */
export function productRow(template: HTMLTemplateElement, product: ProductBody): HTMLTableRowElement {
  return fill(cloneTemplate(template, HTMLTableRowElement), product);
}

/** Tarjeta del móvil y la tableta. */
export function productCard(template: HTMLTemplateElement, product: ProductBody): HTMLLIElement {
  return fill(cloneTemplate(template, HTMLLIElement), product);
}

/** Resalte breve de una fila que cambió. Sin animación si el sistema pide menos movimiento (lo resuelve el CSS). */
export function flash(element: Element): void {
  element.classList.add("is-flashing");
  window.setTimeout(() => element.classList.remove("is-flashing"), 900);
}
