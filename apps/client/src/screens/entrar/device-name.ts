import type { Platform } from "../../platform/runtime";

function webDeviceName(userAgent: string): string {
  if (/android/i.test(userAgent)) return "Navegador del teléfono";
  if (/iphone|ipad/i.test(userAgent)) return "Navegador del iPhone";
  return "Navegador de la computadora";
}

/** Nombre que se propone para este dispositivo. La persona puede cambiarlo. */
export function suggestDeviceName(platform: Platform, userAgent: string): string {
  if (platform === "windows") return "Computadora de la caja";
  if (platform === "android") return "Teléfono Android";
  return webDeviceName(userAgent);
}
