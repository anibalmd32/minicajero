import { type CustomerStatement, getStatement } from "../../api/payments";
import { onEvent, onResync } from "../../realtime/bus";
import { createCoalescedLoad } from "../../ui/coalesced-load";
import { MONEY_CHANGE_EVENT } from "../../ui/money-preferences";
import { invalidIdProblem, loadProblem } from "../../ui/page-problem";
import { showPageProblem, showPageView } from "../../ui/page-state";
import { bindShareButton } from "../../ui/share/share-button";
import { readIdParam } from "../../ui/url-id";
import { statementElements } from "./elements";
import { revertPayment } from "./payment-reversal";
import { STATEMENT_EVENTS, touchesCustomer } from "./statement-live";
import { bindStatementPayment } from "./statement-payment";
import { statementShareMessage } from "./statement-share";
import { renderStatement } from "./statement-view";

const LIVE_WAIT_MS = 300;

const SUBJECT = {
  missingTitle: "No encontramos este cliente",
  missingText: "Puede que el enlace esté incompleto o que el cliente se haya eliminado. Búscalo en Clientes.",
  failedTitle: "No se pudo cargar el estado de cuenta",
};

const elements = statementElements();
const customerId = readIdParam(window.location.search);
let statement: CustomerStatement | null = null;

async function load(): Promise<void> {
  if (customerId === null) return;
  try {
    statement = await getStatement(customerId);
    renderStatement(elements, statement);
    payment.sync(statement);
    showPageView(elements.page, "content");
  } catch (error) {
    if (statement === null) showPageProblem(elements.page, loadProblem(SUBJECT, error));
  }
}

const loader = createCoalescedLoad(load);
const liveLoader = createCoalescedLoad(loader.now, LIVE_WAIT_MS);
const payment = bindStatementPayment(elements, () => statement, loader.now);

function bindActions(): void {
  elements.payButton.addEventListener("click", () => payment.open({ kind: "customer" }));
  bindShareButton(elements.shareButton, async () => (statement ? statementShareMessage(statement) : null));
  elements.pendingRows.addEventListener("click", (event) => {
    const row = event.target instanceof Element ? event.target.closest<HTMLElement>("tr[data-id]") : null;
    const invoice = statement?.pending_invoices.find((item) => item.id === row?.dataset.id);
    if (invoice) payment.open({ kind: "invoice", id: invoice.id, number: invoice.number });
  });
  elements.entryRows.addEventListener("click", async (event) => {
    const target = event.target instanceof Element ? event.target : null;
    if (target?.closest("a")) return;
    const row = target?.closest<HTMLElement>("tr[data-revertir]");
    const button = row?.querySelector<HTMLButtonElement>('[data-accion="revertir"]');
    if (row?.dataset.revertir && button && (await revertPayment(row.dataset.revertir, button))) await loader.now();
  });
  elements.page.querySelector("[data-estado-reintentar]")?.addEventListener("click", () => {
    showPageView(elements.page, "loading");
    void loader.now();
  });
}

function bindLive(id: string): void {
  for (const type of STATEMENT_EVENTS) {
    onEvent(type, (payload) => {
      if (touchesCustomer(type, payload, id)) void liveLoader.request();
    });
  }
  onEvent("data.imported", () => void liveLoader.request());
  onResync(() => void loader.now());
  window.addEventListener(MONEY_CHANGE_EVENT, () => {
    if (statement) renderStatement(elements, statement);
  });
}

if (customerId === null) showPageProblem(elements.page, invalidIdProblem(SUBJECT));
else {
  bindActions();
  bindLive(customerId);
  void loader.now();
}
