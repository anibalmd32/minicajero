import { parseIntegerInput, unitsLabel } from "../../ui/number-input";
import { findLine, setQuantity } from "./cart";
import type { SaleScreen } from "./sale-screen";

function typedQuantityError(parsed: number | null): string {
  return parsed === null ? "Escribe la cantidad." : "La cantidad debe ser un número entero mayor que 0.";
}

/** Aplica la cantidad escrita (recortada al stock) o anota el error de la línea. */
export function applyTypedQuantity(screen: SaleScreen, input: HTMLInputElement, productId: string): void {
  const { marks, sale } = screen.state;
  const line = findLine(sale.cart, productId);
  if (!line) return;
  marks.lineNotices.delete(productId);
  const parsed = parseIntegerInput(input.value);
  if (parsed === null || Number.isNaN(parsed) || parsed < 1) {
    marks.inputErrors.set(productId, typedQuantityError(parsed));
    screen.render();
    return;
  }
  marks.inputErrors.delete(productId);
  marks.serverIssues.delete(productId);
  const applied = setQuantity(sale.cart, productId, parsed);
  if (applied?.capped) {
    marks.lineNotices.set(productId, `Solo hay ${unitsLabel(line.stock)} disponibles.`);
    input.value = String(applied.quantity);
  }
  screen.cartChanged();
}

/** Al salir del campo, muestra la cantidad que vale y quita el error de escritura. */
export function commitQuantity(screen: SaleScreen, input: HTMLInputElement, productId: string): void {
  const line = findLine(screen.state.sale.cart, productId);
  screen.state.marks.inputErrors.delete(productId);
  if (line) input.value = String(line.quantity);
  screen.render();
}

/** Suma o resta una unidad a la línea, dentro de 1..stock. */
export function stepQuantity(screen: SaleScreen, productId: string, step: number): void {
  const line = findLine(screen.state.sale.cart, productId);
  if (!line) return;
  screen.state.marks.inputErrors.delete(productId);
  screen.state.marks.serverIssues.delete(productId);
  setQuantity(screen.state.sale.cart, productId, line.quantity + step);
  screen.cartChanged();
}
