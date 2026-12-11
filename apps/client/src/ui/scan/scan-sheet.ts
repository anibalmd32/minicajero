import { isAvailable, type ScanKind } from "../../platform/scanner";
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

function sheetOfPage(kind: ScanKind): ScanSheetController {
  if (pageSheet) return pageSheet;
  const elements = scanSheetElements();
  pageSheet = new ScanSheetController(elements, kind);
  bindSheetControls(elements, pageSheet);
  return pageSheet;
}

/**
 * Conecta un botón «Escanear» con la vista de cámara de la página. Solo aparece en Android. La cámara se apaga al
 * cerrar la vista, al salir de la página y al ocultar la app; cada código se aplica con `handler` de uno en uno.
 */
export function bindScanButton(button: HTMLButtonElement, handler: ScanHandler): void {
  if (!isAvailable()) return;
  const sheet = sheetOfPage("barcode");
  button.classList.remove("hidden");
  button.addEventListener("click", () => sheet.open(handler, button));
}

/** Lee un solo código QR con la cámara. Resuelve `null` si se cierra la vista sin leer nada. */
export function scanQrOnce(opener: HTMLElement): Promise<string | null> {
  const sheet = sheetOfPage("qr");
  return new Promise((resolve) => {
    let read: string | null = null;
    scanSheetElements().dialog.addEventListener("close", () => resolve(read), { once: true });
    sheet.open(async (code) => {
      read = code;
      return { status: "found", message: "Código leído", close: true };
    }, opener);
  });
}
