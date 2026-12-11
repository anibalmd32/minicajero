import { ApiError } from "../../api/api-error";
import { createInvoice } from "../../api/invoices";
import { bindForm } from "../../ui/form/bind-form";
import { createWedgeGuard } from "../../ui/keyboard-wedge";
import { openModal } from "../../ui/modal";
import { currentRate } from "../../ui/money-preferences";
import { showToast } from "../../ui/toast";
import { toSaleInput } from "./cart";
import { currentBlockingReason } from "./cart-view";
import { completeSale } from "./charge-done";
import { captureReviewBasis, renderChange, renderReview, resetReceivedCurrency, showChanges } from "./review-view";
import { handleSaleError } from "./sale-errors";
import type { SaleScreen } from "./sale-screen";
import { afterCharge, chargeRequest, failedOutcome, type PendingSale, pendingState } from "./sale-store";

const newId = () => crypto.randomUUID();

const NO_ANSWER =
  "No hubo respuesta del servidor. Revisa la conexión y pulsa «Cobrar» otra vez: si ya se registró, no se cobra dos veces.";
const CHECK_NO_ANSWER = "Aún sin respuesta del servidor. Vuelve a comprobarlo: no se cobra dos veces.";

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
    screen.state.reviewBasis = captureReviewBasis(screen);
    if (!screen.elements.dialog.open) openModal(screen.elements.dialog, screen.elements.searchInput);
    if (outcome.message) throw new ApiError(409, outcome.message);
    return;
  }
  screen.elements.dialog.close();
  if (outcome.message) screen.showAlert(outcome.message);
}

/** Envía un cobro y aplica su resultado. `unknown` deja la clave para comprobarla; `rejected` la descarta. */
async function sendCharge(
  screen: SaleScreen,
  request: PendingSale,
  note: string,
): Promise<"done" | "unknown" | "rejected"> {
  try {
    completeSale(screen, request, await createInvoice(request.body, request.key), note);
    return "done";
  } catch (error) {
    const outcome = failedOutcome(error);
    if (outcome === "unknown") return "unknown";
    screen.state.sale = afterCharge(screen.state.sale, request, "rejected", newId);
    screen.saved();
    await rejected(screen, error);
    return "rejected";
  }
}

async function submit(screen: SaleScreen, notes: string): Promise<void> {
  const reason = currentBlockingReason(screen);
  if (reason !== null) throw new ApiError(409, reason);
  const request = chargeRequest(screen.state.sale, buildBody(screen, notes), newId, Date.now());
  screen.state.sale = { ...screen.state.sale, pending: request };
  screen.saved();
  showChanges(screen, []);
  if ((await sendCharge(screen, request, changeNote(screen))) === "unknown") throw new ApiError(0, NO_ANSWER);
}

/** Repite el cobro sin confirmar tal cual se guardó: la misma clave y el mismo cuerpo. */
async function checkCharge(screen: SaleScreen): Promise<void> {
  const pending = screen.state.sale.pending;
  if (pending === null) return;
  try {
    if ((await sendCharge(screen, pending, "")) === "unknown") screen.status(CHECK_NO_ANSWER, "warning");
  } catch (error) {
    if (error instanceof ApiError) screen.showAlert(error.message);
  }
}

/** Ignora el Enter final de un lector USB mientras se revisa el cobro: no envía el formulario por accidente. */
function bindWedgeGuard(form: HTMLFormElement): void {
  const wedge = createWedgeGuard();
  form.addEventListener("keydown", (event) => {
    if (event.key === "Enter") {
      if (!wedge.isWedgeEnter()) return;
      event.preventDefault();
      showToast("Termina el cobro antes de escanear otro producto.", "warning");
      return;
    }
    if (event.key.length === 1 && event.key !== " ") wedge.noteKey();
  });
}

/** Abre la revisión del cobro con la base (precios, tasa e IVA) de este momento. */
function openReview(screen: SaleScreen): void {
  const { dialog, form, receivedInput, notesInput, searchInput } = screen.elements;
  if (dialog.open) return;
  const reason = currentBlockingReason(screen);
  if (reason !== null) {
    screen.status(reason, "warning");
    return;
  }
  form.reset();
  resetReceivedCurrency(form);
  showChanges(screen, []);
  screen.state.reviewBasis = captureReviewBasis(screen);
  renderReview(screen);
  openModal(dialog, searchInput);
  (screen.state.sale.cart.payment_type === "cash" ? receivedInput : notesInput).focus();
}

/** Decide qué hace el botón «Cobrar»: comprobar un cobro sin confirmar, avisar si venció, o abrir la revisión. */
function charge(screen: SaleScreen): void {
  const pending = screen.state.sale.pending;
  if (pending === null) {
    openReview(screen);
    return;
  }
  if (pendingState(screen.state.sale, Date.now()) === "expired") {
    screen.status("Ese cobro ya no se puede comprobar: revisa Facturas o descártalo para seguir.", "warning");
    return;
  }
  void checkCharge(screen);
}

/** Conecta la revisión del cobro. Devuelve cómo cobrar: comprueba un cobro sin confirmar o abre la revisión. */
export function bindCharge(screen: SaleScreen): () => void {
  const { form, receivedInput } = screen.elements;
  bindForm(form, (values) => submit(screen, values.notes ?? ""));
  receivedInput.addEventListener("input", () => renderChange(screen));
  for (const input of form.querySelectorAll<HTMLInputElement>('input[name="moneda_recibida"]')) {
    input.addEventListener("change", () => {
      renderChange(screen);
      receivedInput.focus();
    });
  }
  bindWedgeGuard(form);
  return () => charge(screen);
}
