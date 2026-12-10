import { reportServerStatus } from "../../api/server-status";
import { confirmAction } from "../../ui/confirm";
import { showToast, type ToastKind } from "../../ui/toast";
import { bindCustomerForm } from "./customer-form";
import { sampleElements } from "./elements";
import { bindEventLog } from "./event-log";
import { bindSampleList } from "./sample-list";
import { bindSessionProbe } from "./session-probe";

const TOAST_SAMPLES: Record<ToastKind, string> = {
  success: "Venta guardada",
  info: "Tasa actualizada a las 9:00 a. m.",
  warning: "Quedan 3 unidades de Arroz Mary 1 kg",
  error: "No hay stock suficiente de Café Fama de América 250 g",
};

const elements = sampleElements();
bindCustomerForm(elements.customerDialog, elements.customerForm);
bindSampleList(elements.list, elements.rowTemplate);
bindSessionProbe(elements.sessionButton, elements.sessionOutput);
bindEventLog(elements.eventLog);

for (const button of document.querySelectorAll<HTMLButtonElement>("[data-aviso]")) {
  const kind = button.dataset.aviso as ToastKind;
  button.addEventListener("click", () => showToast(TOAST_SAMPLES[kind], kind));
}

elements.voidButton.addEventListener("click", async () => {
  const confirmed = await confirmAction({
    title: "¿Anular la factura 128?",
    message: "El stock vuelve al inventario y la factura queda marcada como anulada. No se puede deshacer.",
    confirmText: "Anular factura",
    danger: true,
  });
  showToast(confirmed ? "Factura 128 anulada" : "No se anuló la factura", confirmed ? "success" : "info");
});

elements.offlineButton.addEventListener("click", () => reportServerStatus(false));
