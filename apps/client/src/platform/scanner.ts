import { pickBarcodeFormats, pickQrFormats } from "../ui/scan/barcode-formats";
import type { CameraProblem } from "../ui/scan/camera-problems";
import { BarcodeCamera } from "./camera/barcode-camera";
import { platform } from "./runtime";

/** Qué busca la cámara: códigos de barras de productos o el QR de vínculo. */
export type ScanKind = "barcode" | "qr";

/** Cámara que lee códigos sin cerrarse entre uno y otro. */
export type Scanner = {
  start: (onCode: (code: string) => void) => Promise<CameraProblem | null>;
  stop: () => void;
  hasTorch: () => boolean;
  toggleTorch: () => Promise<boolean>;
};

/** El escáner con la cámara solo existe en la app de Android: en web y Windows se usan lectores USB. */
export function isAvailable(): boolean {
  return platform() === "android";
}

/** Crea el escáner sobre un `<video>`. Lee solo mientras la app está visible. */
export function createScanner(video: HTMLVideoElement, kind: ScanKind): Scanner {
  let listener: (code: string) => void = () => undefined;
  const camera = new BarcodeCamera({
    video,
    onRead: (read) => listener(read.code),
    canRead: () => document.visibilityState === "visible",
    pickFormats: kind === "qr" ? pickQrFormats : pickBarcodeFormats,
  });
  return {
    start: (onCode) => {
      listener = onCode;
      return camera.start();
    },
    stop: () => camera.stop(),
    hasTorch: () => camera.hasTorch,
    toggleTorch: () => camera.toggleTorch(),
  };
}

/** Lee un código QR con la cámara. Llega con T-062. */
export async function scanQrCode(): Promise<string> {
  throw new Error("El escáner aún no está disponible");
}
