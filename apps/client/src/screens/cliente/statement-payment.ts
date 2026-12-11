import { type InvoicePaymentResult, type PaymentInput, payInvoice } from "../../api/invoices";
import { type CustomerStatement, payCustomer } from "../../api/payments";
import { bindForm } from "../../ui/form/bind-form";
import type { FormValues } from "../../ui/form/form-values";
import { openModal } from "../../ui/modal";
import { moneyText } from "../../ui/money";
import { displayCurrency, MONEY_CHANGE_EVENT } from "../../ui/money-preferences";
import { customerPaymentSummary, refreshRateAfterConflict } from "../../ui/payment/payment-feedback";
import { createPaymentForm, type PaymentForm } from "../../ui/payment/payment-form";
import { showToast } from "../../ui/toast";
import { customerFullName } from "../clientes/customer-format";
import type { StatementElements } from "./elements";

/** A qué se abona: al cliente (reparto FIFO) o a una factura. */
export type PaymentTarget = { kind: "customer" } | { kind: "invoice"; id: string; number: number };

/** Modal de abono del estado de cuenta. `sync` lo pone al día si otro dispositivo cambia el saldo. */
export type StatementPayment = { open: (target: PaymentTarget) => void; sync: (statement: CustomerStatement) => void };

function invoiceSummary(result: InvoicePaymentResult): string {
  const { payment, invoice } = result;
  const amount = moneyText(payment.amount_usd_cents, payment.amount_bs_cents, displayCurrency()).primary;
  const after = invoice.balance_usd_cents > 0 ? "Queda saldo pendiente." : "La factura quedó pagada.";
  return `Abono de ${amount} a la factura #${invoice.number} registrado. ${after}`;
}

function targetBalance(statement: CustomerStatement, target: PaymentTarget): number | null {
  if (target.kind === "customer") return statement.summary.balance_usd_cents;
  return statement.pending_invoices.find((invoice) => invoice.id === target.id)?.balance_usd_cents ?? null;
}

function pendingTargets(statement: CustomerStatement, target: PaymentTarget) {
  return target.kind === "customer" ? statement.pending_invoices : [];
}

async function pay(statement: CustomerStatement, target: PaymentTarget, input: PaymentInput): Promise<string> {
  if (target.kind === "customer") return customerPaymentSummary(await payCustomer(statement.customer.id, input));
  return invoiceSummary(await payInvoice(target.id, input));
}

function contextText(statement: CustomerStatement, target: PaymentTarget): string {
  const name = customerFullName(statement.customer);
  return target.kind === "customer"
    ? `${name} · abono global, primero a la factura más antigua`
    : `${name} · factura #${target.number}`;
}

function showForm(
  elements: StatementElements,
  form: PaymentForm,
  statement: CustomerStatement,
  target: PaymentTarget,
  balance: number,
): void {
  form.open(balance, contextText(statement, target), pendingTargets(statement, target));
  openModal(elements.dialog);
  elements.form.querySelector<HTMLInputElement>('input[name="amount"]')?.focus();
}

function submitHandler(
  elements: StatementElements,
  form: PaymentForm,
  current: () => CustomerStatement | null,
  target: () => PaymentTarget,
  onPaid: () => Promise<void>,
) {
  return async (values: FormValues) => {
    const statement = current();
    if (!statement) return;
    try {
      showToast(await pay(statement, target(), form.input(values)));
      elements.dialog.close();
      await onPaid();
    } catch (error) {
      await refreshRateAfterConflict(error, form.refresh);
      throw error;
    }
  };
}

/** Conecta el modal de abono. `current` da el estado de cuenta vigente; `onPaid` recarga tras abonar. */
export function bindStatementPayment(
  elements: StatementElements,
  current: () => CustomerStatement | null,
  onPaid: () => Promise<void>,
): StatementPayment {
  const form = createPaymentForm(elements.form);
  let target: PaymentTarget = { kind: "customer" };
  bindForm(
    elements.form,
    submitHandler(elements, form, current, () => target, onPaid),
  );
  window.addEventListener(MONEY_CHANGE_EVENT, form.refresh);
  const open = (next: PaymentTarget) => {
    const statement = current();
    const balance = statement ? targetBalance(statement, next) : null;
    if (!statement || balance === null || balance <= 0) return;
    target = next;
    showForm(elements, form, statement, next, balance);
  };
  const sync = (statement: CustomerStatement) => {
    if (!elements.dialog.open) return;
    form.setBalance(targetBalance(statement, target) ?? 0, pendingTargets(statement, target));
  };
  return { open, sync };
}
