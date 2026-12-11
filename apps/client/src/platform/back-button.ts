import { exit, onBackButtonPress } from "@tauri-apps/api/app";
import { platform } from "./runtime";

/** Escucha el botón atrás de Android. Mientras escucha, Android no cierra la app por su cuenta. */
export async function onAndroidBack(handler: (canGoBack: boolean) => void): Promise<void> {
  if (platform() !== "android") return;
  await onBackButtonPress(({ canGoBack }) => handler(canGoBack));
}

/** Cierra la app de Android. */
export function exitApp(): Promise<void> {
  return exit(0);
}
