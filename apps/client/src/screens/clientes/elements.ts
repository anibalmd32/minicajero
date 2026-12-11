import { requiredElement } from "../../ui/dom";

/** Elementos de la pantalla de clientes que usa su script. */
export function customerElements(root: ParentNode = document) {
  const list = requiredElement(root, "#lista-clientes", HTMLElement);
  return {
    newButton: requiredElement(root, "#cliente-nuevo", HTMLButtonElement),
    filtersForm: requiredElement(root, "#clientes-filtros", HTMLFormElement),
    searchInput: requiredElement(root, "#clientes-busqueda", HTMLInputElement),
    debtorsToggle: requiredElement(root, "#clientes-deudores", HTMLInputElement),
    list,
    rows: requiredElement(list, "[data-filas]", HTMLElement),
    cards: requiredElement(list, "[data-tarjetas]", HTMLElement),
    emptyAction: requiredElement(list, "[data-vacio-accion]", HTMLButtonElement),
    rowTemplate: requiredElement(root, "#fila-cliente", HTMLTemplateElement),
    cardTemplate: requiredElement(root, "#tarjeta-cliente", HTMLTemplateElement),
    dialog: requiredElement(root, "#cliente-modal", HTMLDialogElement),
    form: requiredElement(root, "#cliente-formulario", HTMLFormElement),
  };
}

/** Elementos de la pantalla de clientes. */
export type CustomerElements = ReturnType<typeof customerElements>;
