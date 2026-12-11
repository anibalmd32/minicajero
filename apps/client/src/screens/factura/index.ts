import { getInvoice, type InvoiceDetailBody } from "../../api/invoices";
import { onEvent, onResync } from "../../realtime/bus";
import { createCoalescedLoad } from "../../ui/coalesced-load";
import { MONEY_CHANGE_EVENT } from "../../ui/money-preferences";
import { invalidIdProblem, loadProblem } from "../../ui/page-problem";
import { showPageProblem, showPageView } from "../../ui/page-state";
import { bindShareButton } from "../../ui/share/share-button";
import { readIdParam } from "../../ui/url-id";
import { revertPayment } from "../cliente/payment-reversal";
import { bindDetailPayment } from "./detail-payment";
import { renderInvoice } from "./detail-view";
import { bindVoid } from "./detail-void";
import { detailElements } from "./elements";
import { invoiceShareMessage } from "./invoice-share";

const LIVE_WAIT_MS = 300;
const SUBJECT = {
  missingTitle: "No encontramos esta factura",
  missingText: "Puede que el enlace esté incompleto. Búscala por su número en Facturas.",
  failedTitle: "No se pudo cargar la factura",
};

const elements = detailElements();
const invoiceId = readIdParam(window.location.search);
let invoice: InvoiceDetailBody | null = null;

async function load(): Promise<void> {
  if (invoiceId === null) return;
  try {
    invoice = await getInvoice(invoiceId);
    renderInvoice(elements, invoice);
    payment.sync(invoice);
    voiding.sync(invoice);
    showPageView(elements.page, "content");
  } catch (error) {
    if (invoice === null) showPageProblem(elements.page, loadProblem(SUBJECT, error));
  }
}

const loader = createCoalescedLoad(load);
const liveLoader = createCoalescedLoad(loader.now, LIVE_WAIT_MS);
const payment = bindDetailPayment(elements, () => invoice, loader.now);
const voiding = bindVoid(elements, () => invoice, loader.now);

function bindActions(): void {
  elements.payButton.addEventListener("click", payment.open);
  elements.voidButton.addEventListener("click", voiding.open);
  bindShareButton(elements.shareButton, async () => (invoice ? invoiceShareMessage(invoice) : null));
  elements.payments.addEventListener("click", async (event) => {
    const button =
      event.target instanceof Element ? event.target.closest<HTMLButtonElement>('[data-accion="revertir"]') : null;
    if (button?.dataset.id && (await revertPayment(button.dataset.id, button))) await loader.now();
  });
  elements.page.querySelector("[data-estado-reintentar]")?.addEventListener("click", () => {
    showPageView(elements.page, "loading");
    void loader.now();
  });
}

function bindLive(id: string): void {
  onEvent("invoice.voided", (payload) => payload.id === id && void liveLoader.request());
  onEvent("payment.created", (payload) => payload.invoice_id === id && void liveLoader.request());
  onEvent("payment.deleted", (payload) => payload.invoice_id === id && void liveLoader.request());
  onEvent("customer.changed", (payload) => payload.id === invoice?.customer_id && void liveLoader.request());
  onEvent("data.imported", () => void liveLoader.request());
  onResync(() => void loader.now());
  window.addEventListener(MONEY_CHANGE_EVENT, () => invoice && renderInvoice(elements, invoice));
}

if (invoiceId === null) showPageProblem(elements.page, invalidIdProblem(SUBJECT));
else {
  bindActions();
  bindLive(invoiceId);
  void loader.now();
}
