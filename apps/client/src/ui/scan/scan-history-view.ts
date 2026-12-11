import { cloneTemplate } from "../dom";
import type { ScanEntry } from "./scan-history";
import type { ScanSheetElements } from "./scan-sheet-elements";

function row(elements: ScanSheetElements, entry: ScanEntry): HTMLLIElement {
  const item = cloneTemplate(elements.rowTemplate, HTMLLIElement);
  item.dataset.tone = entry.tone;
  item.dataset.id = entry.id;
  const message = item.querySelector("[data-mensaje]");
  const code = item.querySelector("[data-codigo]");
  if (message) message.textContent = entry.message;
  if (code) code.textContent = entry.code;
  return item;
}

/** Pinta la lista de escaneos recientes, el más nuevo arriba. */
export function renderScanHistory(elements: ScanSheetElements, entries: readonly ScanEntry[]): void {
  elements.empty.classList.toggle("hidden", entries.length > 0);
  elements.list.replaceChildren(...entries.map((entry) => row(elements, entry)));
}
