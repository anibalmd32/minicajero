import { ApiError } from "../../api/api-error";
import { type InvoiceDetailBody, voidInvoice } from "../../api/invoices";
import { bindForm } from "../../ui/form/bind-form";
import { openModal } from "../../ui/modal";
import { sheetAmount } from "../../ui/print/sheet-money";
import { showToast } from "../../ui/toast";
import { voidStockText } from "./detail-text";
import type { DetailElements } from "./elements";

/** Anulación: abrirla y avisarle si otro dispositivo anula la misma factura. */
export type VoidFlow = { open: () => void; sync: (invoice: InvoiceDetailBody) => void };

function part(form: HTMLFormElement, name: string): HTMLElement {
  return form.querySelector<HTMLElement>(`[data-anular="${name}"]`) ?? form;
}

function fill(form: HTMLFormElement, invoice: InvoiceDetailBody): void {
  part(form, "resumen").textContent =
    `Vas a anular la factura #${invoice.number} por ${sheetAmount(invoice.total_usd_cents, invoice.total_bs_cents)}.`;
  part(form, "stock").textContent = voidStockText(invoice);
  const payments = part(form, "abonos");
  const hasPayments = invoice.payments_usd_cents > 0;
  payments.classList.toggle("hidden", !hasPayments);
  payments.textContent = hasPayments
    ? `Tiene abonos por ${sheetAmount(invoice.payments_usd_cents, invoice.payments_bs_cents)}. Quedan registrados y no se devuelven solos: reintégralos al cliente si corresponde.`
    : "";
}

function markVoided(form: HTMLFormElement, voided: boolean): void {
  part(form, "ya-anulada").classList.toggle("hidden", !voided);
  (part(form, "confirmar") as HTMLButtonElement).disabled = voided;
}

async function submitVoid(
  elements: DetailElements,
  current: () => InvoiceDetailBody | null,
  onVoided: () => Promise<void>,
  reason: string,
): Promise<void> {
  const invoice = current();
  if (!invoice || invoice.status === "void") return;
  if (reason === "") throw new ApiError(400, "Escribe el motivo", { reason: "Escribe por qué se anula la factura." });
  const voided = await voidInvoice(invoice.id, reason);
  elements.voidDialog.close();
  const done = `Factura #${voided.number} anulada.`;
  showToast(
    voided.warning ? `${done} ${voided.warning}` : `${done} El stock volvió al inventario.`,
    voided.warning ? "warning" : "success",
  );
  await onVoided();
}

/** Conecta la anulación: pide el motivo; el modal es la confirmación. `onVoided` recarga el detalle. */
export function bindVoid(
  elements: DetailElements,
  current: () => InvoiceDetailBody | null,
  onVoided: () => Promise<void>,
): VoidFlow {
  const form = elements.voidForm;
  bindForm(form, (values) => submitVoid(elements, current, onVoided, values.reason ?? ""));
  const open = () => {
    const invoice = current();
    if (!invoice || invoice.status === "void") return;
    form.reset();
    fill(form, invoice);
    markVoided(form, false);
    openModal(elements.voidDialog);
  };
  const sync = (invoice: InvoiceDetailBody) => {
    if (elements.voidDialog.open) markVoided(form, invoice.status === "void");
  };
  return { open, sync };
}
