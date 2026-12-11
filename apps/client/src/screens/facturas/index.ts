import { getCustomer } from "../../api/customers";
import { scheduleAtBusinessMidnight } from "../../ui/business-day";
import { customerFullName } from "../clientes/customer-format";
import { invoiceElements } from "./elements";
import { bindFiltersBar } from "./invoice-filters-bar";
import { createInvoiceList, type InvoiceList } from "./invoice-list";
import { bindInvoiceRealtime } from "./invoice-realtime";

const elements = invoiceElements();
let list: InvoiceList;
const filters = bindFiltersBar(elements, (offset) => list.goTo(offset));
list = createInvoiceList(elements, filters.current);

async function showCustomerChip(id: string): Promise<void> {
  elements.customerChip.classList.remove("hidden");
  const customer = await getCustomer(id).catch(() => null);
  elements.customerName.textContent = customer
    ? `${customerFullName(customer)} (${customer.document})`
    : "No encontrado";
}

elements.customerClear.addEventListener("click", () => {
  filters.clearCustomer();
  elements.searchInput.focus();
});
elements.emptyAction.addEventListener("click", () => {
  if (elements.emptyAction.dataset.quitaFiltros === "true") filters.clear();
  else window.location.assign("/ventas");
});

const customerId = filters.current().customerId;
if (customerId) void showCustomerChip(customerId);
bindInvoiceRealtime(list);
scheduleAtBusinessMidnight(() => void list.reload());
void list.goTo(0);
