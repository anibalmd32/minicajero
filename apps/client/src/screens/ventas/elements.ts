import { requiredElement } from "../../ui/dom";

function searchElements(root: ParentNode) {
  const zone = requiredElement(root, "#venta-resultados-zona", HTMLElement);
  return {
    searchForm: requiredElement(root, "#venta-buscar", HTMLFormElement),
    searchInput: requiredElement(root, "#venta-busqueda", HTMLInputElement),
    scanButton: requiredElement(root, "#venta-escanear", HTMLButtonElement),
    status: requiredElement(root, "#venta-estado", HTMLElement),
    resultsZone: zone,
    results: requiredElement(zone, "#venta-resultados", HTMLElement),
    resultsMore: requiredElement(zone, "[data-resultados-mas]", HTMLElement),
    resultsRetry: requiredElement(zone, "[data-resultados-reintentar]", HTMLButtonElement),
    resultTemplate: requiredElement(root, "#resultado-producto", HTMLTemplateElement),
  };
}

function cartElements(root: ParentNode) {
  return {
    cart: requiredElement(root, "#venta", HTMLElement),
    count: requiredElement(root, "[data-venta-cuenta]", HTMLElement),
    clearButton: requiredElement(root, "#venta-vaciar", HTMLButtonElement),
    paymentInputs: [...root.querySelectorAll<HTMLInputElement>('input[name="venta-pago"]')],
    noRate: requiredElement(root, "#venta-sin-tasa", HTMLElement),
    pendingNotice: requiredElement(root, "#venta-pendiente", HTMLElement),
    pendingText: requiredElement(root, "[data-pendiente-texto]", HTMLElement),
    pendingActions: requiredElement(root, "[data-pendiente-acciones]", HTMLElement),
    discardButton: requiredElement(root, "#venta-descartar", HTMLButtonElement),
    empty: requiredElement(root, "#venta-vacia", HTMLElement),
    lines: requiredElement(root, "#venta-lineas", HTMLUListElement),
    lineTemplate: requiredElement(root, "#linea-venta", HTMLTemplateElement),
    taxRow: requiredElement(root, "#venta-iva-fila", HTMLElement),
    taxLabel: requiredElement(root, "#venta-iva-texto", HTMLElement),
    rateUsed: requiredElement(root, "#venta-tasa", HTMLElement),
    alert: requiredElement(root, "#venta-alerta", HTMLElement),
    chargeButton: requiredElement(root, "#venta-cobrar", HTMLButtonElement),
    chargeLabel: requiredElement(root, "[data-cobrar-texto]", HTMLElement),
    summaryChargeLabel: requiredElement(root, "[data-resumen-cobrar-texto]", HTMLElement),
    reason: requiredElement(root, "#venta-motivo", HTMLElement),
    summaryCount: requiredElement(root, "[data-resumen-cuenta]", HTMLElement),
    summaryTotal: requiredElement(root, "[data-resumen-total]", HTMLElement),
    summaryCharge: requiredElement(root, "#venta-resumen-cobrar", HTMLButtonElement),
  };
}

function customerElements(root: ParentNode) {
  const picker = requiredElement(root, "#venta-cliente", HTMLElement);
  return {
    customerPicker: picker,
    customerLabelHint: requiredElement(picker, "[data-cliente-opcional]", HTMLElement),
    customerFinder: requiredElement(picker, "[data-cliente-buscador]", HTMLElement),
    customerInput: requiredElement(picker, "#venta-cliente-busqueda", HTMLInputElement),
    customerOptions: requiredElement(picker, "#venta-cliente-opciones", HTMLElement),
    customerChosen: requiredElement(picker, "[data-cliente-elegido]", HTMLElement),
    customerChange: requiredElement(picker, "[data-cliente-cambiar]", HTMLButtonElement),
    customerFeedback: requiredElement(picker, "#venta-cliente-aviso", HTMLElement),
    customerTemplate: requiredElement(root, "#opcion-cliente", HTMLTemplateElement),
  };
}

function reviewElements(root: ParentNode) {
  const form = requiredElement(root, "#venta-formulario", HTMLFormElement);
  return {
    dialog: requiredElement(root, "#venta-modal", HTMLDialogElement),
    form,
    changes: requiredElement(form, "[data-cambios]", HTMLElement),
    changesList: requiredElement(form, "[data-cambios-lista]", HTMLUListElement),
    receivedInput: requiredElement(form, "#venta-recibido", HTMLInputElement),
    changeResult: requiredElement(form, "#venta-vuelto", HTMLElement),
    notesInput: requiredElement(form, "#venta-nota", HTMLInputElement),
    submitButton: requiredElement(form, "[data-confirmar-venta]", HTMLButtonElement),
  };
}

/** Elementos de la pantalla de ventas que usa su script. */
export function saleElements(root: ParentNode = document) {
  return { ...searchElements(root), ...cartElements(root), ...customerElements(root), ...reviewElements(root) };
}

/** Elementos de la pantalla de ventas. */
export type SaleElements = ReturnType<typeof saleElements>;
