import { requiredElement } from "../../ui/dom";

function listElements(root: ParentNode) {
  const list = requiredElement(root, "#lista-productos", HTMLElement);
  return {
    list,
    rows: requiredElement(list, "[data-filas]", HTMLElement),
    cards: requiredElement(list, "[data-tarjetas]", HTMLElement),
    threshold: requiredElement(list, "[data-umbral]", HTMLElement),
    emptyAction: requiredElement(list, "[data-vacio-accion]", HTMLButtonElement),
    rowTemplate: requiredElement(root, "#fila-producto", HTMLTemplateElement),
    cardTemplate: requiredElement(root, "#tarjeta-producto", HTMLTemplateElement),
  };
}

/** Elementos de la pantalla de inventario que usa su script. */
export function inventoryElements(root: ParentNode = document) {
  return {
    ...listElements(root),
    newButton: requiredElement(root, "#producto-nuevo", HTMLButtonElement),
    scanButton: requiredElement(root, "#productos-escanear", HTMLButtonElement),
    codeScanButton: requiredElement(root, "#producto-codigo-escanear", HTMLButtonElement),
    filtersForm: requiredElement(root, "#productos-filtros", HTMLFormElement),
    searchInput: requiredElement(root, "#productos-busqueda", HTMLInputElement),
    productDialog: requiredElement(root, "#producto-modal", HTMLDialogElement),
    productForm: requiredElement(root, "#producto-formulario", HTMLFormElement),
    stockDialog: requiredElement(root, "#stock-modal", HTMLDialogElement),
    stockForm: requiredElement(root, "#stock-formulario", HTMLFormElement),
    historyDialog: requiredElement(root, "#historial-modal", HTMLDialogElement),
    historyList: requiredElement(root, "#lista-historial", HTMLElement),
    historyTemplate: requiredElement(root, "#fila-historial", HTMLTemplateElement),
  };
}

/** Elementos de la pantalla de inventario. */
export type InventoryElements = ReturnType<typeof inventoryElements>;
