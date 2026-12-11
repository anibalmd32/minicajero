import { printPage } from "../../platform/print";
import { platform } from "../../platform/runtime";
import { showToast } from "../toast";
import {
  DEFAULT_PRINT_FORMAT,
  defaultPrintFormat,
  PRINT_FORMATS,
  type PrintFormat,
  pageRule,
  parsePrintFormat,
  ticketPageHeightMm,
} from "./print-format";
import { clearAutoPrintParam, isAutoPrintRequested, readStoredFormat, storeFormat } from "./print-preferences";

/** Partes de la barra de impresión y la hoja. */
export type PrintParts = { sheet: HTMLElement; formatSelect: HTMLSelectElement; printButton: HTMLButtonElement };

/** Imprimir, y lanzar la impresión pedida con `?auto=1` cuando la hoja esté lista. */
export type PrintPage = { print: () => void; runAutoPrint: () => void };

type PrintState = { format: PrintFormat; autoPrint: boolean; rule: CSSStyleSheet };

function updatePageRule(parts: PrintParts, state: PrintState): void {
  const height = state.format === "ticket" ? ticketPageHeightMm(parts.sheet.getBoundingClientRect().height) : undefined;
  state.rule.replaceSync(pageRule(state.format, height));
}

function applyFormat(parts: PrintParts, state: PrintState, next: PrintFormat): void {
  state.format = next;
  for (const option of PRINT_FORMATS)
    document.body.classList.toggle(`print-format-${option.value}`, option.value === next);
  parts.formatSelect.value = next;
  updatePageRule(parts, state);
}

function print(parts: PrintParts, state: PrintState): void {
  if (parts.printButton.disabled) return;
  updatePageRule(parts, state);
  printPage(document.title).catch(() =>
    showToast("No se pudo abrir la impresión. Vuelve a la factura o al estado de cuenta y usa «Compartir».", "error"),
  );
}

function bindControls(parts: PrintParts, state: PrintState): void {
  parts.formatSelect.replaceChildren(
    ...PRINT_FORMATS.map((option) =>
      Object.assign(document.createElement("option"), { value: option.value, textContent: option.label }),
    ),
  );
  parts.formatSelect.addEventListener("change", () => {
    const next = parsePrintFormat(parts.formatSelect.value) ?? DEFAULT_PRINT_FORMAT;
    storeFormat(next);
    applyFormat(parts, state, next);
  });
  parts.printButton.addEventListener("click", () => print(parts, state));
  window.addEventListener("beforeprint", () => updatePageRule(parts, state));
  window.addEventListener("resize", () => updatePageRule(parts, state));
}

/**
 * Barra de impresión: formato (Carta, A4, Ticket; `?formato=` o el último elegido), regla `@page` acorde (el ticket
 * con el alto de la hoja) e Imprimir. La regla va en una hoja construida, no en un `<style>`: la CSP de Tauri no
 * admite estilos en línea.
 */
export function setupPrintPage(parts: PrintParts): PrintPage {
  const params = new URLSearchParams(window.location.search);
  const rule = new CSSStyleSheet();
  document.adoptedStyleSheets = [...document.adoptedStyleSheets, rule];
  const fallback = defaultPrintFormat(platform() === "android");
  const format = parsePrintFormat(params.get("formato")) ?? readStoredFormat() ?? fallback;
  const state: PrintState = { format, autoPrint: isAutoPrintRequested(params), rule };
  bindControls(parts, state);
  applyFormat(parts, state, state.format);
  const runAutoPrint = () => {
    if (!state.autoPrint) return;
    state.autoPrint = false;
    clearAutoPrintParam();
    window.requestAnimationFrame(() => window.setTimeout(() => print(parts, state), 0));
  };
  return { print: () => print(parts, state), runAutoPrint };
}
