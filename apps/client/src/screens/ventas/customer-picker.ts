import { errorMessage } from "../../api/api-error";
import { type CustomerBody, listCustomers } from "../../api/customers";
import { debounce } from "../../ui/debounce";
import { cloneTemplate, setText } from "../../ui/dom";
import { customerFullName } from "../clientes/customer-format";
import type { SaleScreen } from "./sale-screen";

const OPTIONS_LIMIT = 8;
type PickerState = { options: CustomerBody[]; active: number; request: number };

function optionRow(screen: SaleScreen, customer: CustomerBody, index: number, active: number): HTMLDivElement {
  const row = cloneTemplate(screen.elements.customerTemplate, HTMLDivElement);
  row.id = `venta-cliente-opcion-${index}`;
  row.dataset.index = String(index);
  setText(row, "[data-nombre]", customerFullName(customer));
  setText(row, "[data-meta]", customer.document);
  row.setAttribute("aria-selected", String(index === active));
  return row;
}

function showOptions(screen: SaleScreen, picker: PickerState, open: boolean): void {
  const { customerOptions, customerInput } = screen.elements;
  customerOptions.replaceChildren(...picker.options.map((c, i) => optionRow(screen, c, i, picker.active)));
  const visible = open && picker.options.length > 0;
  customerOptions.classList.toggle("hidden", !visible);
  customerInput.setAttribute("aria-expanded", String(visible));
  if (picker.active >= 0) customerInput.setAttribute("aria-activedescendant", `venta-cliente-opcion-${picker.active}`);
  else customerInput.removeAttribute("aria-activedescendant");
}

async function search(screen: SaleScreen, picker: PickerState): Promise<void> {
  const q = screen.elements.customerInput.value.trim();
  const request = ++picker.request;
  try {
    const page = await listCustomers({ q, debtorsOnly: false, limit: OPTIONS_LIMIT, offset: 0 });
    if (request !== picker.request) return;
    Object.assign(picker, { options: page.items, active: page.items.length > 0 && q !== "" ? 0 : -1 });
    screen.elements.customerFeedback.textContent = page.items.length === 0 ? `Nadie coincide con «${q}».` : "";
    showOptions(screen, picker, document.activeElement === screen.elements.customerInput);
  } catch (error) {
    if (request === picker.request) screen.elements.customerFeedback.textContent = errorMessage(error);
  }
}

function choose(screen: SaleScreen, picker: PickerState, customer: CustomerBody | undefined): void {
  if (!customer) return;
  const { cart } = screen.state.sale;
  cart.customer = {
    id: customer.id,
    name: customerFullName(customer),
    document: customer.document,
    balance_usd_cents: customer.balance_usd_cents,
  };
  Object.assign(picker, { options: [], active: -1 });
  screen.elements.customerInput.value = "";
  screen.elements.customerFeedback.textContent = "";
  showOptions(screen, picker, false);
  screen.cartChanged();
  screen.elements.searchInput.focus({ preventScroll: true });
}

function onKey(screen: SaleScreen, picker: PickerState, event: KeyboardEvent): void {
  const count = picker.options.length;
  if ((event.key === "ArrowDown" || event.key === "ArrowUp") && count > 0) {
    event.preventDefault();
    picker.active = (picker.active + (event.key === "ArrowDown" ? 1 : -1) + count) % count;
    showOptions(screen, picker, true);
  } else if (event.key === "Enter") {
    event.preventDefault();
    choose(screen, picker, picker.options[picker.active]);
  } else if (event.key === "Escape" && !screen.elements.customerOptions.classList.contains("hidden")) {
    event.preventDefault();
    showOptions(screen, picker, false);
  }
}

/** Conecta el buscador de clientes: escribir busca, flechas y Enter eligen, «Cambiar» vuelve a buscar. */
export function bindCustomerPicker(screen: SaleScreen): void {
  const picker: PickerState = { options: [], active: -1, request: 0 };
  const { customerInput, customerOptions, customerChange } = screen.elements;
  const searchSoon = debounce(() => void search(screen, picker), 200);
  customerInput.addEventListener("input", searchSoon);
  customerInput.addEventListener("focus", () => void search(screen, picker));
  customerInput.addEventListener("keydown", (event) => onKey(screen, picker, event));
  customerInput.addEventListener("blur", () => showOptions(screen, picker, false));
  customerOptions.addEventListener("mousedown", (event) => event.preventDefault());
  customerOptions.addEventListener("click", (event) => {
    const row = event.target instanceof Element ? event.target.closest<HTMLElement>("[data-index]") : null;
    if (row) choose(screen, picker, picker.options[Number(row.dataset.index)]);
  });
  customerChange.addEventListener("click", () => {
    screen.state.sale.cart.customer = null;
    screen.cartChanged();
    window.requestAnimationFrame(() => customerInput.focus());
  });
}
