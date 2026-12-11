import { invoke } from "@tauri-apps/api/core";
import { platform } from "./runtime";

/** Abre el diálogo de impresión del sistema: `window.print()` en web y Windows; en Android, `PrintManager`, que también guarda como PDF. */
export async function printPage(title: string): Promise<void> {
  if (platform() === "android") return invoke<void>("print_current_page", { title });
  window.print();
}
