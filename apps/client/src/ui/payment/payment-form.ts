import { ApiError } from "../../api/api-error";
import type { PaymentInput } from "../../api/invoices";
import { clearFieldErrors } from "../form/field-errors";
import type { FormValues } from "../form/form-values";
import { currentRate, displayCurrency } from "../money-preferences";
import { formatCentsInput, numberForRequest, parseDecimalInput } from "../number-input";
import { amountError } from "./payment-amount";
import type { PendingTarget } from "./payment-fifo";
import { type PaymentParts, type PaymentState, paymentParts, selectedCurrency } from "./payment-form-parts";
import { renderPaymentPreview } from "./payment-form-preview";
import { settleAmountCents } from "./payment-preview";

/** Formulario de abono reutilizable: a una factura o global al cliente (con reparto FIFO). */
export type PaymentForm = {
  open: (balanceUsdCents: number, context: string, pending?: PendingTarget[]) => void;
  setBalance: (balanceUsdCents: number, pending?: PendingTarget[]) => void;
  refresh: () => void;
  input: (values: FormValues) => PaymentInput;
};

function settleAll(form: HTMLFormElement, parts: PaymentParts, state: PaymentState): void {
  const rate = currentRate();
  if (rate === null || state.balance <= 0) return;
  parts.amount.value = formatCentsInput(settleAmountCents(state.balance, selectedCurrency(parts), rate));
  clearFieldErrors(form, "amount");
  state.filledBySettle = true;
  renderPaymentPreview(parts, state);
  parts.amount.focus();
}

function bindEvents(form: HTMLFormElement, parts: PaymentParts, state: PaymentState): void {
  for (const input of parts.currencies) {
    input.addEventListener("change", () => {
      if (state.filledBySettle) settleAll(form, parts, state);
      else renderPaymentPreview(parts, state);
      parts.amount.focus();
    });
  }
  parts.amount.addEventListener("input", () => {
    state.filledBySettle = false;
    renderPaymentPreview(parts, state);
  });
  parts.settle.addEventListener("click", () => settleAll(form, parts, state));
}

function buildInput(parts: PaymentParts, values: FormValues): PaymentInput {
  const text = values.amount ?? "";
  const problem = amountError(text);
  if (problem) throw new ApiError(400, "Revisa el monto", { amount: problem });
  return {
    amount: numberForRequest(parseDecimalInput(text), text),
    currency: selectedCurrency(parts),
    notes: values.notes ? values.notes : null,
    expected_rate: currentRate(),
  };
}

/** Conecta el formulario de abono de `PaymentFields.astro` dentro de `form`. */
export function createPaymentForm(form: HTMLFormElement): PaymentForm {
  const parts = paymentParts(form);
  const state: PaymentState = { balance: 0, pending: [], filledBySettle: false };
  bindEvents(form, parts, state);
  const setBalance = (balance: number, pending: PendingTarget[] = []) => {
    Object.assign(state, { balance, pending });
    renderPaymentPreview(parts, state);
  };
  const open = (balance: number, context: string, pending?: PendingTarget[]) => {
    form.reset();
    state.filledBySettle = false;
    parts.context.textContent = context;
    for (const input of parts.currencies) input.checked = input.value === displayCurrency();
    setBalance(balance, pending);
  };
  return { open, setBalance, refresh: () => renderPaymentPreview(parts, state), input: (v) => buildInput(parts, v) };
}
