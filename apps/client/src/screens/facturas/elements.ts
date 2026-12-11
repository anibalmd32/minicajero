import { requiredElement } from "../../ui/dom";

/** Elementos del listado de facturas que usa su script. */
export function invoiceElements(root: ParentNode = document) {
  const list = requiredElement(root, "#lista-facturas", HTMLElement);
  const form = requiredElement(root, "#facturas-filtros", HTMLFormElement);
  return {
    form,
    searchInput: requiredElement(form, "#facturas-busqueda", HTMLInputElement),
    statusInputs: [...form.querySelectorAll<HTMLInputElement>('input[name="estado"]')],
    fromInput: requiredElement(form, "#facturas-desde", HTMLInputElement),
    toInput: requiredElement(form, "#facturas-hasta", HTMLInputElement),
    presetButtons: [...form.querySelectorAll<HTMLButtonElement>("[data-rango]")],
    clearDates: requiredElement(form, "#facturas-sin-fechas", HTMLButtonElement),
    customerChip: requiredElement(form, "#facturas-cliente", HTMLElement),
    customerName: requiredElement(form, "#facturas-cliente-nombre", HTMLElement),
    customerClear: requiredElement(form, "#facturas-cliente-quitar", HTMLButtonElement),
    list,
    rows: requiredElement(list, "[data-filas]", HTMLElement),
    cards: requiredElement(list, "[data-tarjetas]", HTMLElement),
    emptyAction: requiredElement(list, "[data-vacio-accion]", HTMLButtonElement),
    rowTemplate: requiredElement(root, "#fila-factura", HTMLTemplateElement),
    cardTemplate: requiredElement(root, "#tarjeta-factura", HTMLTemplateElement),
  };
}

/** Elementos del listado de facturas. */
export type InvoiceElements = ReturnType<typeof invoiceElements>;
