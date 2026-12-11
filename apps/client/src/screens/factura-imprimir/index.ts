import { getInvoice } from "../../api/invoices";
import { requiredElement } from "../../ui/dom";
import { invoiceUrl } from "../../ui/links";
import { invalidIdProblem, loadProblem } from "../../ui/page-problem";
import { renderBusinessHeader } from "../../ui/print/print-business";
import { printChrome, showPrintProblem, showPrintView } from "../../ui/print/print-chrome";
import { setupPrintPage } from "../../ui/print/print-page";
import { startPrintShell } from "../../ui/print/print-shell";
import { readIdParam } from "../../ui/url-id";
import { renderInvoiceSheet } from "./invoice-sheet";

const SUBJECT = {
  missingTitle: "No encontramos esta factura",
  missingText: "Puede que el enlace esté incompleto. Búscala por su número en Facturas.",
  failedTitle: "No se pudo cargar la factura",
};

const chrome = printChrome();
const sheet = requiredElement(document, "#hoja", HTMLElement);
const template = requiredElement(document, "#hoja-linea", HTMLTemplateElement);
const page = setupPrintPage({ sheet, formatSelect: chrome.formatSelect, printButton: chrome.printButton });
const invoiceId = readIdParam(window.location.search);

async function load(id: string): Promise<void> {
  showPrintView(chrome, sheet, "loading");
  try {
    const [settings, invoice] = await Promise.all([startPrintShell(), getInvoice(id)]);
    renderBusinessHeader(sheet, settings);
    renderInvoiceSheet(sheet, template, invoice);
    chrome.title.textContent = `Factura #${invoice.number}`;
    document.title = `Factura ${invoice.number}${settings?.business_name ? ` - ${settings.business_name}` : ""}`;
    showPrintView(chrome, sheet, "sheet");
    page.runAutoPrint();
  } catch (error) {
    showPrintProblem(chrome, sheet, loadProblem(SUBJECT, error));
  }
}

if (invoiceId === null) showPrintProblem(chrome, sheet, invalidIdProblem(SUBJECT));
else {
  chrome.back.href = invoiceUrl(invoiceId);
  chrome.retry.addEventListener("click", () => void load(invoiceId));
  void load(invoiceId);
}
