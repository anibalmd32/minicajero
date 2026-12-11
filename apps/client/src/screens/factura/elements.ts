import { requiredElement } from "../../ui/dom";

function dialogElements(root: ParentNode) {
  return {
    paymentDialog: requiredElement(root, "#factura-abono-modal", HTMLDialogElement),
    paymentForm: requiredElement(root, "#factura-abono-formulario", HTMLFormElement),
    voidDialog: requiredElement(root, "#anular-modal", HTMLDialogElement),
    voidForm: requiredElement(root, "#anular-formulario", HTMLFormElement),
  };
}

/** Elementos del detalle de factura que usa su script. */
export function detailElements(root: ParentNode = document) {
  return {
    ...dialogElements(root),
    page: requiredElement(root, "#factura", HTMLElement),
    crumb: requiredElement(root, "#factura-miga", HTMLElement),
    title: requiredElement(root, "#factura-titulo", HTMLElement),
    date: requiredElement(root, "#factura-fecha", HTMLElement),
    printLink: requiredElement(root, "#factura-imprimir", HTMLAnchorElement),
    shareButton: requiredElement(root, "#factura-compartir", HTMLButtonElement),
    payButton: requiredElement(root, "#factura-abonar", HTMLButtonElement),
    voidButton: requiredElement(root, "#factura-anular", HTMLButtonElement),
    voidNotice: requiredElement(root, "#factura-anulada", HTMLElement),
    customer: requiredElement(root, "#factura-cliente", HTMLElement),
    customerLinks: requiredElement(root, "#factura-cliente-enlaces", HTMLElement),
    statementLink: requiredElement(root, "#factura-estado-cuenta", HTMLAnchorElement),
    customerInvoices: requiredElement(root, "#factura-sus-facturas", HTMLAnchorElement),
    paymentType: requiredElement(root, "#factura-pago", HTMLElement),
    rate: requiredElement(root, "#factura-tasa", HTMLElement),
    notesBlock: requiredElement(root, "#factura-notas-bloque", HTMLElement),
    notes: requiredElement(root, "#factura-notas", HTMLElement),
    units: requiredElement(root, "#factura-unidades", HTMLElement),
    lines: requiredElement(root, "[data-lineas]", HTMLElement),
    lineTemplate: requiredElement(root, "#linea-factura", HTMLTemplateElement),
    credit: requiredElement(root, "#factura-credito", HTMLElement),
    noPayments: requiredElement(root, "#factura-sin-abonos", HTMLElement),
    payments: requiredElement(root, "[data-abonos]", HTMLElement),
    paymentTemplate: requiredElement(root, "#abono-factura", HTMLTemplateElement),
  };
}

/** Elementos del detalle de factura. */
export type DetailElements = ReturnType<typeof detailElements>;
