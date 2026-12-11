import type { CustomerBody } from "../../api/customers";
import { cloneTemplate, setText } from "../../ui/dom";
import { customerStatementUrl } from "../../ui/links";
import { renderMoney } from "../../ui/money-render";
import { customerFullName, formatPhone, owes } from "./customer-format";

function fillMoney(element: HTMLElement, customer: CustomerBody): void {
  for (const money of element.querySelectorAll<HTMLElement>("[data-money]")) {
    money.dataset.usdCents = String(customer.balance_usd_cents);
    money.classList.toggle("text-error", owes(customer));
    money.classList.toggle("font-semibold", owes(customer));
  }
  renderMoney(element);
}

function fillLinks(element: HTMLElement, customer: CustomerBody, name: string): void {
  for (const link of element.querySelectorAll<HTMLAnchorElement>("[data-estado-cuenta]")) {
    link.href = customerStatementUrl(customer.id);
    if (!link.querySelector("[data-money]")) link.setAttribute("aria-label", `Estado de cuenta de ${name}`);
  }
  for (const button of element.querySelectorAll<HTMLButtonElement>("[data-accion]")) {
    button.dataset.id = customer.id;
    button.setAttribute("aria-label", `${button.textContent?.trim() ?? ""} a ${name}`);
  }
}

function fill<T extends HTMLElement>(element: T, customer: CustomerBody): T {
  const name = customerFullName(customer);
  const phone = formatPhone(customer.phone);
  element.dataset.id = customer.id;
  setText(element, "[data-nombre]", name);
  setText(element, "[data-documento]", customer.document);
  setText(element, "[data-telefono]", phone);
  setText(element, "[data-telefono-corto]", phone);
  setText(element, "[data-meta]", [customer.document, phone].filter((part) => part !== "").join(" · "));
  fillMoney(element, customer);
  fillLinks(element, customer, name);
  return element;
}

/** Fila de la tabla de escritorio. */
export function customerRow(template: HTMLTemplateElement, customer: CustomerBody): HTMLTableRowElement {
  return fill(cloneTemplate(template, HTMLTableRowElement), customer);
}

/** Tarjeta compacta del móvil. */
export function customerCard(template: HTMLTemplateElement, customer: CustomerBody): HTMLLIElement {
  return fill(cloneTemplate(template, HTMLLIElement), customer);
}
