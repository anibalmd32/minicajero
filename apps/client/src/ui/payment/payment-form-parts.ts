import { requiredElement } from "../dom";
import type { PendingTarget } from "./payment-fifo";
import type { PaymentCurrency } from "./payment-preview";

/** Partes del formulario de abono (`PaymentFields.astro`). */
export type PaymentParts = {
  context: HTMLElement;
  balance: HTMLElement;
  symbol: HTMLElement;
  settle: HTMLButtonElement;
  preview: HTMLElement;
  noRate: HTMLElement;
  amount: HTMLInputElement;
  currencies: HTMLInputElement[];
};

/** Estado del formulario: saldo, facturas para el reparto y si el monto lo puso «Saldar todo». */
export type PaymentState = { balance: number; pending: PendingTarget[]; filledBySettle: boolean };

/** Busca las partes del formulario una sola vez. */
export function paymentParts(form: HTMLFormElement): PaymentParts {
  return {
    context: requiredElement(form, '[data-pago="contexto"]', HTMLElement),
    balance: requiredElement(form, '[data-pago="saldo"]', HTMLElement),
    symbol: requiredElement(form, '[data-pago="simbolo"]', HTMLElement),
    settle: requiredElement(form, '[data-pago="saldar"]', HTMLButtonElement),
    preview: requiredElement(form, '[data-pago="vista"]', HTMLElement),
    noRate: requiredElement(form, '[data-pago="sin-tasa"]', HTMLElement),
    amount: requiredElement(form, 'input[name="amount"]', HTMLInputElement),
    currencies: [...form.querySelectorAll<HTMLInputElement>('input[name="currency"]')],
  };
}

/** Moneda elegida (dólares si ninguna). */
export function selectedCurrency(parts: PaymentParts): PaymentCurrency {
  return parts.currencies.find((input) => input.checked)?.value === "VES" ? "VES" : "USD";
}
