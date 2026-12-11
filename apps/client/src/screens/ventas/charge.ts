import { ApiError, isOutcomeUnknown } from "../../api/api-error";
import { createInvoice } from "../../api/invoices";
import { bindForm } from "../../ui/form/bind-form";
import { openModal } from "../../ui/modal";
import { currentRate } from "../../ui/money-preferences";
import { toSaleInput } from "./cart";
import { currentBlockingReason } from "./cart-view";
import { completeSale } from "./charge-done";
import { renderChange, renderReview, resetReceivedCurrency } from "./review-view";
import { handleSaleError } from "./sale-errors";
import type { SaleScreen } from "./sale-screen";
import { afterCharge, chargeRequest } from "./sale-store";

const NO_ANSWER =
  "No hubo respuesta del servidor. Revisa la conexión y pulsa «Cobrar» otra vez: si ya se registró, no se cobra dos veces.";

function showChanges(screen: SaleScreen, changes: string[]): void {
  const { changes: box, changesList } = screen.elements;
  changesList.replaceChildren(
    ...changes.map((text) => Object.assign(document.createElement("li"), { textContent: text })),
  );
  box.classList.toggle("hidden", changes.length === 0);
}

function buildBody(screen: SaleScreen, notes: string) {
  const { sale, taxPercent } = screen.state;
  return () => ({ ...toSaleInput(sale.cart, currentRate(), taxPercent ?? 0), notes: notes === "" ? null : notes });
}

function changeNote(screen: SaleScreen): string {
  return screen.state.sale.cart.payment_type === "cash" &&
    screen.elements.changeResult.textContent?.startsWith("Vuelto")
    ? (screen.elements.changeResult.textContent ?? "")
    : "";
}

async function rejected(screen: SaleScreen, error: unknown): Promise<void> {
  const outcome = await handleSaleError(screen, error);
  if (outcome.keepOpen) {
    renderReview(screen);
    showChanges(screen, outcome.changes);
    if (outcome.message) throw new ApiError(409, outcome.message);
    return;
  }
  screen.elements.dialog.close();
  if (outcome.message) screen.showAlert(outcome.message);
}

async function submit(screen: SaleScreen, notes: string): Promise<void> {
  const reason = currentBlockingReason(screen);
  if (reason !== null) throw new ApiError(409, reason);
  const request = chargeRequest(screen.state.sale, buildBody(screen, notes), () => crypto.randomUUID());
  screen.state.sale = { ...screen.state.sale, pending: request };
  screen.saved();
  showChanges(screen, []);
  const note = changeNote(screen);
  try {
    completeSale(screen, request, await createInvoice(request.body, request.key), note);
  } catch (error) {
    if (isOutcomeUnknown(error)) throw new ApiError(0, NO_ANSWER);
    screen.state.sale = afterCharge(screen.state.sale, request, "rejected");
    screen.saved();
    await rejected(screen, error);
  }
}

/** Conecta la revisión del cobro. Devuelve cómo abrirla (botón, barra del móvil o F4). */
export function bindCharge(screen: SaleScreen): () => void {
  const { dialog, form, receivedInput, notesInput, searchInput } = screen.elements;
  bindForm(form, (values) => submit(screen, values.notes ?? ""));
  receivedInput.addEventListener("input", () => renderChange(screen));
  for (const input of form.querySelectorAll<HTMLInputElement>('input[name="moneda_recibida"]')) {
    input.addEventListener("change", () => {
      renderChange(screen);
      receivedInput.focus();
    });
  }
  return () => {
    if (dialog.open) return;
    const reason = currentBlockingReason(screen);
    if (reason !== null) return screen.status(reason, "warning");
    form.reset();
    resetReceivedCurrency(form);
    showChanges(screen, []);
    renderReview(screen);
    openModal(dialog, searchInput);
    (screen.state.sale.cart.payment_type === "cash" ? receivedInput : notesInput).focus();
  };
}
