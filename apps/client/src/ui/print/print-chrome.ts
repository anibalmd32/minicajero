import { requiredElement, setText } from "../dom";
import type { PageProblem } from "../page-state";

/** Vista de una página imprimible. */
export type PrintView = "loading" | "error" | "sheet";

/** Partes comunes de `PrintLayout.astro`. */
export function printChrome(root: ParentNode = document) {
  return {
    back: requiredElement(root, "#impresion-volver", HTMLAnchorElement),
    title: requiredElement(root, "#impresion-titulo", HTMLElement),
    formatSelect: requiredElement(root, "#impresion-formato", HTMLSelectElement),
    printButton: requiredElement(root, "#impresion-imprimir", HTMLButtonElement),
    retry: requiredElement(root, "[data-impresion-reintentar]", HTMLButtonElement),
  };
}

/** Partes de la barra de impresión. */
export type PrintChrome = ReturnType<typeof printChrome>;

/** Muestra carga, error u hoja; Imprimir solo funciona con la hoja. */
export function showPrintView(chrome: PrintChrome, sheet: HTMLElement, view: PrintView): void {
  for (const block of document.querySelectorAll<HTMLElement>("[data-impresion]")) {
    block.classList.toggle("hidden", block.dataset.impresion !== view);
  }
  sheet.classList.toggle("hidden", view !== "sheet");
  chrome.printButton.disabled = view !== "sheet";
}

/** Muestra el error de carga; sin «Reintentar» si no sirve. */
export function showPrintProblem(chrome: PrintChrome, sheet: HTMLElement, problem: PageProblem): void {
  setText(document, "[data-impresion-titulo]", problem.title);
  setText(document, "[data-impresion-texto]", problem.text);
  chrome.retry.classList.toggle("hidden", !problem.canRetry);
  showPrintView(chrome, sheet, "error");
}
