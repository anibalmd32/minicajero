import { type CustomerBody, listCustomers } from "../../api/customers";
import { replaceKeyed, setText } from "../../ui/dom";
import { createList, type ListController } from "../../ui/list";
import { type CustomerFilters, customerEmptyState } from "./customer-filters";
import type { VisibleCustomers } from "./customer-live";
import { customerCard, customerRow } from "./customer-row";
import type { CustomerElements } from "./elements";

const PAGE_SIZE = 20;

/** Listado de clientes con su página visible, para editar filas sin recargar. */
export type CustomerList = ListController & {
  find: (id: string) => CustomerBody | undefined;
  visible: () => VisibleCustomers;
  replace: (customer: CustomerBody) => void;
};

function renderEmpty(elements: CustomerElements, filters: CustomerFilters): void {
  const empty = customerEmptyState(filters);
  setText(elements.list, "[data-empty-title]", empty.title);
  setText(elements.list, "[data-empty-text]", empty.text);
  elements.emptyAction.textContent = empty.action;
  elements.emptyAction.dataset.quitaFiltros = String(empty.clears);
}

/** Monta el listado. `filters` da los filtros vigentes en cada carga. */
export function createCustomerList(elements: CustomerElements, filters: () => CustomerFilters): CustomerList {
  const items = new Map<string, CustomerBody>();
  const render = (customers: CustomerBody[]) => {
    items.clear();
    for (const customer of customers) items.set(customer.id, customer);
    elements.rows.replaceChildren(...customers.map((c) => customerRow(elements.rowTemplate, c)));
    elements.cards.replaceChildren(...customers.map((c) => customerCard(elements.cardTemplate, c)));
  };
  const load = (offset: number) => {
    const current = filters();
    renderEmpty(elements, current);
    return listCustomers({ ...current, limit: PAGE_SIZE, offset });
  };
  const list = createList<CustomerBody>({
    root: elements.list,
    noun: { one: "cliente", other: "clientes" },
    load,
    render,
  });
  const replace = (customer: CustomerBody) => {
    if (!items.has(customer.id)) return;
    items.set(customer.id, customer);
    replaceKeyed(elements.rows, customer.id, customerRow(elements.rowTemplate, customer));
    replaceKeyed(elements.cards, customer.id, customerCard(elements.cardTemplate, customer));
  };
  const visible = () => ({ ids: new Set(items.keys()), debtorsOnly: filters().debtorsOnly });
  return { ...list, find: (id) => items.get(id), visible, replace };
}
