import { requiredElement } from "../dom";

/** Elementos de la vista de cámara (`components/ScanSheet.astro`). */
export function scanSheetElements(root: ParentNode = document) {
  const dialog = requiredElement(root, "#escaner", HTMLDialogElement);
  return {
    dialog,
    video: requiredElement(dialog, "[data-escaner-video]", HTMLVideoElement),
    guide: requiredElement(dialog, "[data-escaner-guia]", HTMLElement),
    notice: requiredElement(dialog, "[data-escaner-aviso]", HTMLElement),
    spinner: requiredElement(dialog, "[data-escaner-cargando]", HTMLElement),
    message: requiredElement(dialog, "[data-escaner-mensaje]", HTMLElement),
    retry: requiredElement(dialog, "[data-escaner-reintentar]", HTMLButtonElement),
    torch: requiredElement(dialog, "[data-escaner-linterna]", HTMLButtonElement),
    close: requiredElement(dialog, "[data-escaner-cerrar]", HTMLButtonElement),
    done: requiredElement(dialog, "[data-escaner-listo]", HTMLButtonElement),
    empty: requiredElement(dialog, "[data-escaner-vacio]", HTMLElement),
    list: requiredElement(dialog, "[data-escaner-lista]", HTMLUListElement),
    rowTemplate: requiredElement(root, "#escaner-fila", HTMLTemplateElement),
  };
}

/** Elementos de la vista de cámara. */
export type ScanSheetElements = ReturnType<typeof scanSheetElements>;
