import { invoke } from "@tauri-apps/api/core";
import { platform } from "./runtime";

/** Solo la app de Android comparte con la hoja del sistema (el WebView no tiene `navigator.share`). */
export function canShare(): boolean {
  return platform() === "android";
}

/** Abre la hoja de compartir de Android con un texto. */
export function shareText(text: string): Promise<void> {
  return invoke<void>("share_text", { text });
}
