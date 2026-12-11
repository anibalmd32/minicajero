import type { DetectedCode } from "../../ui/scan/barcode-formats";

/** Detector de códigos del navegador (`BarcodeDetector`). */
export interface BarcodeDetectorInstance {
  detect(source: HTMLVideoElement): Promise<DetectedCode[]>;
}

interface BarcodeDetectorClass {
  new (options: { formats: string[] }): BarcodeDetectorInstance;
  getSupportedFormats(): Promise<string[]>;
}

function barcodeDetectorClass(): BarcodeDetectorClass | null {
  const candidate = (globalThis as { BarcodeDetector?: BarcodeDetectorClass }).BarcodeDetector;
  return typeof candidate === "function" ? candidate : null;
}

/** Crea un detector con los formatos pedidos que este WebView sabe leer; `null` si no lee ninguno. */
export async function createDetector(
  pickFormats: (supported: readonly string[]) => string[],
): Promise<BarcodeDetectorInstance | null> {
  const Detector = barcodeDetectorClass();
  if (!Detector) return null;
  try {
    const formats = pickFormats(await Detector.getSupportedFormats());
    return formats.length > 0 ? new Detector({ formats }) : null;
  } catch {
    return null;
  }
}
