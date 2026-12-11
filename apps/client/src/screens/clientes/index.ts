import { consumeFlag } from "../../ui/url-state";
import { bindFiltersBar } from "./customer-filters-bar";
import { bindCustomerForm } from "./customer-form";
import { type CustomerList, createCustomerList } from "./customer-list";
import { bindCustomerRealtime } from "./customer-realtime";
import { removeCustomer } from "./customer-removal";
import { customerElements } from "./elements";

const elements = customerElements();
let list: CustomerList;
const filters = bindFiltersBar(elements, (offset) => list.goTo(offset));
list = createCustomerList(elements, filters.current);

const form = bindCustomerForm(elements, (customer, created) => {
  if (created) void list.reload();
  else list.replace(customer);
});

function focusAfterRemoval(index: number): void {
  const buttons = [...elements.list.querySelectorAll<HTMLButtonElement>('[data-accion="eliminar"]')].filter(
    (button) => button.offsetParent !== null,
  );
  (buttons[Math.min(index, buttons.length - 1)] ?? elements.newButton).focus();
}

async function remove(id: string, button: HTMLButtonElement): Promise<void> {
  const customer = list.find(id);
  if (!customer) return;
  if (!(await removeCustomer(customer, button))) {
    button.focus();
    return;
  }
  const index = [...(button.closest("[data-id]")?.parentElement?.children ?? [])].findIndex((row) =>
    row.contains(button),
  );
  await list.reload();
  focusAfterRemoval(Math.max(index, 0));
}

elements.list.addEventListener("click", (event) => {
  const button = event.target instanceof Element ? event.target.closest<HTMLButtonElement>("[data-accion]") : null;
  const id = button?.dataset.id ?? "";
  if (button?.dataset.accion === "editar") form.open(list.find(id));
  if (button?.dataset.accion === "eliminar") void remove(id, button);
});
elements.newButton.addEventListener("click", () => form.open());
elements.emptyAction.addEventListener("click", () =>
  elements.emptyAction.dataset.quitaFiltros === "true" ? filters.clear() : form.open(),
);

bindCustomerRealtime(list, form);
void list.goTo(0);
if (consumeFlag("nuevo")) form.open();
