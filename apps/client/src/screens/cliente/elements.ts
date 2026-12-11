import { requiredElement } from "../../ui/dom";

/** Elementos del estado de cuenta que usa su script. */
export function statementElements(root: ParentNode = document) {
  return {
    page: requiredElement(root, "#estado-cuenta", HTMLElement),
    name: requiredElement(root, "#cliente-nombre", HTMLElement),
    meta: requiredElement(root, "#cliente-meta", HTMLElement),
    invoicesLink: requiredElement(root, "#cliente-facturas", HTMLAnchorElement),
    printLink: requiredElement(root, "#cliente-imprimir", HTMLAnchorElement),
    shareButton: requiredElement(root, "#cliente-compartir", HTMLButtonElement),
    payButton: requiredElement(root, "#cliente-abonar", HTMLButtonElement),
    pendingSection: requiredElement(root, "#cliente-pendientes", HTMLElement),
    pendingRows: requiredElement(root, "[data-filas-pendientes]", HTMLElement),
    pendingTemplate: requiredElement(root, "#fila-pendiente", HTMLTemplateElement),
    entriesCount: requiredElement(root, "#movimientos-cuenta", HTMLElement),
    entriesEmpty: requiredElement(root, "#movimientos-vacio", HTMLElement),
    entriesTable: requiredElement(root, "#movimientos-tabla", HTMLElement),
    entryRows: requiredElement(root, "[data-filas-movimientos]", HTMLElement),
    entryTemplate: requiredElement(root, "#fila-movimiento", HTMLTemplateElement),
    dialog: requiredElement(root, "#abono-modal", HTMLDialogElement),
    form: requiredElement(root, "#abono-formulario", HTMLFormElement),
  };
}

/** Elementos del estado de cuenta. */
export type StatementElements = ReturnType<typeof statementElements>;
