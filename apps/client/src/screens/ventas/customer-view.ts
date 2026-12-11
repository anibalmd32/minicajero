import { setText } from "../../ui/dom";
import { setMoney } from "../../ui/money-slot";
import type { SaleScreen } from "./sale-screen";

/** Pinta el cliente elegido o el buscador, y si es obligatorio (fiado). */
export function renderCustomer(screen: SaleScreen): void {
  const { elements } = screen;
  const { customer, payment_type } = screen.state.sale.cart;
  for (const input of elements.paymentInputs) input.checked = input.value === payment_type;
  elements.customerLabelHint.textContent = payment_type === "credit" ? "(obligatorio para fiar)" : "(opcional)";
  elements.customerFinder.classList.toggle("hidden", customer !== null);
  elements.customerChosen.classList.toggle("hidden", customer === null);
  elements.customerChosen.classList.toggle("flex", customer !== null);
  if (!customer) return;
  setText(elements.customerChosen, "[data-cliente-nombre]", customer.name);
  setText(elements.customerChosen, "[data-cliente-documento]", customer.document);
  const debt = elements.customerChosen.querySelector<HTMLElement>("[data-cliente-deuda]");
  debt?.classList.toggle("hidden", customer.balance_usd_cents <= 0);
  if (debt) setMoney(debt, customer.balance_usd_cents);
  elements.customerChange.setAttribute("aria-label", `Cambiar el cliente ${customer.name}`);
}
