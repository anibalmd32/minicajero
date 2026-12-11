import { isAvailable } from "../../platform/scanner";
import type { ScanHandler } from "./scan-queue";
import { ScanSheetController } from "./scan-sheet-controller";
import { type ScanSheetElements, scanSheetElements } from "./scan-sheet-elements";

function bindSheetControls(elements: ScanSheetElements, sheet: ScanSheetController): void {
  const close = () => elements.dialog.close();
  elements.close.addEventListener("click", close);
  elements.done.addEventListener("click", close);
  elements.retry.addEventListener("click", () => void sheet.startCamera());
  elements.torch.addEventListener("click", () => void sheet.toggleTorch());
  elements.dialog.addEventListener("close", () => sheet.pauseCamera());
  window.addEventListener("pagehide", close);
  document.addEventListener("visibilitychange", () => {
    if (!elements.dialog.open) return;
    if (document.visibilityState === "visible") void sheet.startCamera();
    else sheet.pauseCamera();
  });
}

let pageSheet: ScanSheetController | null = null;

function sheetOfPage(): ScanSheetController {
  if (pageSheet) return pageSheet;
  const elements = scanSheetElements();
  pageSheet = new ScanSheetController(elements);
  bindSheetControls(elements, pageSheet);
  return pageSheet;
}

/**
 * Conecta un botón «Escanear» con la vista de cámara de la página. Solo aparece en Android. La cámara se apaga al
 * cerrar la vista, al salir de la página y al ocultar la app; cada código se aplica con `handler` de uno en uno.
 */
export function bindScanButton(button: HTMLButtonElement, handler: ScanHandler): void {
  if (!isAvailable()) return;
  const sheet = sheetOfPage();
  button.classList.remove("hidden");
  button.addEventListener("click", () => sheet.open(handler, button));
}
