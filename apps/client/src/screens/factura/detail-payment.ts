import { type InvoiceDetailBody, payInvoice } from "../../api/invoices";
import { bindForm } from "../../ui/form/bind-form";
import type { FormValues } from "../../ui/form/form-values";
import { openModal } from "../../ui/modal";
import { moneyText } from "../../ui/money";
import { displayCurrency, MONEY_CHANGE_EVENT } from "../../ui/money-preferences";
import { refreshRateAfterConflict } from "../../ui/payment/payment-feedback";
import { createPaymentForm, type PaymentForm } from "../../ui/payment/payment-form";
import { showToast } from "../../ui/toast";
import { customerFullName } from "../clientes/customer-format";
import type { DetailElements } from "./elements";

/** Abono a la factura con el formulario compartido de T-055. */
export type DetailPayment = { open: () => void; sync: (invoice: InvoiceDetailBody) => void };

function context(invoice: InvoiceDetailBody): string {
  const who = invoice.customer ? customerFullName(invoice.customer) : "Cliente";
  return `${who} · factura #${invoice.number}`;
}

async function submitPayment(
  elements: DetailElements,
  form: PaymentForm,
  current: () => InvoiceDetailBody | null,
  onPaid: () => Promise<void>,
  values: FormValues,
): Promise<void> {
  const invoice = current();
  if (!invoice) return;
  try {
    const result = await payInvoice(invoice.id, form.input(values));
    const amount = moneyText(
      result.payment.amount_usd_cents,
      result.payment.amount_bs_cents,
      displayCurrency(),
    ).primary;
    const after = result.invoice.balance_usd_cents > 0 ? "Queda saldo pendiente." : "La factura quedó pagada.";
    elements.paymentDialog.close();
    showToast(`Abono de ${amount} registrado. ${after}`);
    await onPaid();
  } catch (error) {
    await refreshRateAfterConflict(error, form.refresh);
    throw error;
  }
}

/** Conecta el modal de abono. `onPaid` recarga el detalle. */
export function bindDetailPayment(
  elements: DetailElements,
  current: () => InvoiceDetailBody | null,
  onPaid: () => Promise<void>,
): DetailPayment {
  const form = createPaymentForm(elements.paymentForm);
  bindForm(elements.paymentForm, (values) => submitPayment(elements, form, current, onPaid, values));
  window.addEventListener(MONEY_CHANGE_EVENT, form.refresh);
  const open = () => {
    const invoice = current();
    if (!invoice || invoice.balance_usd_cents <= 0) return;
    form.open(invoice.balance_usd_cents, context(invoice));
    openModal(elements.paymentDialog);
    elements.paymentForm.querySelector<HTMLInputElement>('input[name="amount"]')?.focus();
  };
  const sync = (invoice: InvoiceDetailBody) => {
    if (elements.paymentDialog.open) form.setBalance(invoice.status === "void" ? 0 : invoice.balance_usd_cents);
  };
  return { open, sync };
}
