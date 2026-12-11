import { formatRate } from "../money";
import { formatBs, formatUsd } from "../money-format";
import { currentRate } from "../money-preferences";
import { renderMoneyElement } from "../money-render";
import { enteredAmountCents } from "./payment-amount";
import { allocateFifo } from "./payment-fifo";
import type { PaymentParts, PaymentState } from "./payment-form-parts";
import { selectedCurrency } from "./payment-form-parts";
import { type PaymentCurrency, type PaymentPreview, previewPayment, settleAmountCents } from "./payment-preview";

type Tone = "" | "text-error" | "text-success";

function line(text: string, tone: Tone = ""): HTMLElement {
  const element = document.createElement("span");
  element.className = `block ${tone}`.trim();
  element.textContent = text;
  return element;
}

function outcome(result: PaymentPreview, currency: PaymentCurrency, rate: number, balance: number): HTMLElement {
  if (result.exceeds) {
    const max = currency === "USD" ? formatUsd(balance) : formatBs(settleAmountCents(balance, "VES", rate));
    return line(`Supera el saldo pendiente: como máximo ${max}.`, "text-error");
  }
  if (result.settles) return line("Con este abono se salda toda la deuda.", "text-success");
  return line(`Saldo después del abono: ${formatUsd(result.remaining_usd_cents)}.`);
}

function fifoLines(state: PaymentState, result: PaymentPreview, currency: PaymentCurrency, rate: number) {
  if (state.pending.length < 2 || result.exceeds) return [];
  return allocateFifo(state.pending, result, currency, rate).map((part) =>
    line(
      `Factura #${part.number}: ${formatUsd(part.usd_cents)} (${formatBs(part.bs_cents)})${part.settles ? " · queda pagada" : ""}`,
    ),
  );
}

/** Repinta símbolo, saldo, aviso de tasa, conversión y reparto entre facturas. */
export function renderPaymentPreview(parts: PaymentParts, state: PaymentState): void {
  const rate = currentRate();
  const currency = selectedCurrency(parts);
  parts.symbol.textContent = currency === "USD" ? "$" : "Bs";
  parts.noRate.classList.toggle("hidden", rate !== null);
  parts.settle.disabled = rate === null || state.balance <= 0;
  parts.balance.dataset.usdCents = String(state.balance);
  renderMoneyElement(parts.balance);
  const cents = enteredAmountCents(parts.amount.value);
  if (rate === null || cents === null) {
    parts.preview.replaceChildren(rate === null ? "" : `Tasa vigente: Bs ${formatRate(rate)} por $.`);
    return;
  }
  const result = previewPayment(cents, currency, rate, state.balance);
  const equivalent = currency === "USD" ? formatBs(result.bs_cents) : formatUsd(result.usd_cents);
  parts.preview.replaceChildren(
    line(`Equivale a ${equivalent} con la tasa Bs ${formatRate(rate)} por $.`),
    outcome(result, currency, rate, state.balance),
    ...fifoLines(state, result, currency, rate),
  );
}
