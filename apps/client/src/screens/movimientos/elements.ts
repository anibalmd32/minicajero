import { requiredElement } from "../../ui/dom";

/** Elementos de la pantalla de movimientos que usa su script. */
export function movementElements(root: ParentNode = document) {
  const list = requiredElement(root, "#lista-movimientos", HTMLElement);
  return {
    live: requiredElement(root, "#movimientos-vivo", HTMLElement),
    summary: requiredElement(root, "#resumen-dia", HTMLElement),
    filtersForm: requiredElement(root, "#movimientos-filtros", HTMLFormElement),
    product: requiredElement(root, "#filtro-producto", HTMLInputElement),
    productOptions: requiredElement(root, "#filtro-producto-opciones", HTMLDataListElement),
    reason: requiredElement(root, "#filtro-motivo", HTMLSelectElement),
    device: requiredElement(root, "#filtro-dispositivo", HTMLSelectElement),
    from: requiredElement(root, "#filtro-desde", HTMLInputElement),
    to: requiredElement(root, "#filtro-hasta", HTMLInputElement),
    clearButton: requiredElement(root, "#filtros-quitar", HTMLButtonElement),
    list,
    rows: requiredElement(list, "[data-filas]", HTMLOListElement),
    moreButton: requiredElement(root, "#movimientos-mas", HTMLButtonElement),
    newButton: requiredElement(root, "#movimientos-nuevos", HTMLButtonElement),
    rowTemplate: requiredElement(root, "#fila-movimiento", HTMLTemplateElement),
  };
}

/** Elementos de la pantalla de movimientos. */
export type MovementElements = ReturnType<typeof movementElements>;
