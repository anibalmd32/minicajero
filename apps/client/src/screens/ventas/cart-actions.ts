import { confirmAction } from "../../ui/confirm";
import { removeLine } from "./cart";
import { applyTypedQuantity, commitQuantity, stepQuantity } from "./cart-quantity";
import { clearAllMarks, clearProductMarks } from "./line-marks";
import type { SaleScreen } from "./sale-screen";
import { discardExpired, newSale } from "./sale-store";

const newId = () => crypto.randomUUID();

function lineOf(target: EventTarget | null): { item: HTMLElement; id: string } | null {
  const item = target instanceof Element ? target.closest<HTMLElement>("li[data-id]") : null;
  return item?.dataset.id ? { item, id: item.dataset.id } : null;
}

function focusSearch(screen: SaleScreen): void {
  screen.elements.searchInput.focus({ preventScroll: true });
}

function removeProduct(screen: SaleScreen, id: string, item: HTMLElement): void {
  const next = item.nextElementSibling ?? item.previousElementSibling;
  removeLine(screen.state.sale.cart, id);
  clearProductMarks(screen.state.marks, id);
  screen.cartChanged();
  const target = next?.querySelector<HTMLElement>('[data-accion="quitar"]');
  if (target) target.focus();
  else focusSearch(screen);
}

function onLineClick(screen: SaleScreen, event: MouseEvent): void {
  const button = event.target instanceof Element ? event.target.closest<HTMLButtonElement>("[data-accion]") : null;
  const line = lineOf(button);
  if (!button || !line) return;
  if (button.dataset.accion === "menos") stepQuantity(screen, line.id, -1);
  if (button.dataset.accion === "mas") stepQuantity(screen, line.id, 1);
  if (button.dataset.accion === "quitar") removeProduct(screen, line.id, line.item);
}

async function clearSale(screen: SaleScreen): Promise<void> {
  const ok = await confirmAction({
    title: "¿Vaciar la venta?",
    message: "Se quitan todos los productos y el cliente. No se cobra nada.",
    confirmText: "Vaciar",
    danger: true,
  });
  if (!ok) return;
  screen.state.sale = newSale(newId);
  clearAllMarks(screen.state.marks);
  screen.cartChanged();
  focusSearch(screen);
}

function bindQuantityInputs(screen: SaleScreen): void {
  const { lines } = screen.elements;
  const quantityTarget = (event: Event) => {
    const input = event.target;
    const line = lineOf(input);
    return input instanceof HTMLInputElement && input.hasAttribute("data-cantidad") && line
      ? { input, id: line.id }
      : null;
  };
  lines.addEventListener("input", (event) => {
    const target = quantityTarget(event);
    if (target) applyTypedQuantity(screen, target.input, target.id);
  });
  lines.addEventListener("focusout", (event) => {
    const target = quantityTarget(event);
    if (target) commitQuantity(screen, target.input, target.id);
  });
  lines.addEventListener("keydown", (event) => {
    if (event.key !== "Enter" || !quantityTarget(event)) return;
    event.preventDefault();
    focusSearch(screen);
  });
}

/** Conecta las líneas (cantidad, una más o menos, quitar), la forma de pago y «Vaciar». */
export function bindCartActions(screen: SaleScreen): void {
  const { lines, clearButton, paymentInputs, discardButton } = screen.elements;
  lines.addEventListener("click", (event) => onLineClick(screen, event));
  bindQuantityInputs(screen);
  clearButton.addEventListener("click", () => void clearSale(screen));
  discardButton.addEventListener("click", () => {
    screen.state.sale = discardExpired(screen.state.sale, Date.now());
    screen.saved();
    screen.elements.searchInput.focus({ preventScroll: true });
  });
  for (const input of paymentInputs) {
    input.addEventListener("change", () => {
      if (!input.checked) return;
      screen.state.sale.cart.payment_type = input.value === "credit" ? "credit" : "cash";
      screen.cartChanged();
      if (input.value === "credit" && !screen.state.sale.cart.customer) screen.elements.customerInput.focus();
    });
  }
}
