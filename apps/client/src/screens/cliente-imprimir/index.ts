import { getStatement } from "../../api/payments";
import { requiredElement } from "../../ui/dom";
import { customerStatementUrl } from "../../ui/links";
import { invalidIdProblem, loadProblem } from "../../ui/page-problem";
import { renderBusinessHeader } from "../../ui/print/print-business";
import { printChrome, showPrintProblem, showPrintView } from "../../ui/print/print-chrome";
import { setupPrintPage } from "../../ui/print/print-page";
import { startPrintShell } from "../../ui/print/print-shell";
import { readIdParam } from "../../ui/url-id";
import { customerFullName } from "../clientes/customer-format";
import { renderStatementSheet } from "./statement-sheet";

const SUBJECT = {
  missingTitle: "No encontramos este cliente",
  missingText: "Puede que el enlace esté incompleto o que el cliente se haya eliminado.",
  failedTitle: "No se pudo cargar el estado de cuenta",
};

const chrome = printChrome();
const sheet = requiredElement(document, "#hoja", HTMLElement);
const template = requiredElement(document, "#hoja-movimiento", HTMLTemplateElement);
const page = setupPrintPage({ sheet, formatSelect: chrome.formatSelect, printButton: chrome.printButton });
const customerId = readIdParam(window.location.search);

async function load(id: string): Promise<void> {
  showPrintView(chrome, sheet, "loading");
  try {
    const [settings, statement] = await Promise.all([startPrintShell(), getStatement(id)]);
    renderBusinessHeader(sheet, settings);
    renderStatementSheet(sheet, template, statement);
    const name = customerFullName(statement.customer);
    chrome.title.textContent = `Estado de cuenta · ${name}`;
    document.title = `Estado de cuenta ${name}${settings?.business_name ? ` - ${settings.business_name}` : ""}`;
    showPrintView(chrome, sheet, "sheet");
    page.runAutoPrint();
  } catch (error) {
    showPrintProblem(chrome, sheet, loadProblem(SUBJECT, error));
  }
}

if (customerId === null) showPrintProblem(chrome, sheet, invalidIdProblem(SUBJECT));
else {
  chrome.back.href = customerStatementUrl(customerId);
  chrome.retry.addEventListener("click", () => void load(customerId));
  void load(customerId);
}
