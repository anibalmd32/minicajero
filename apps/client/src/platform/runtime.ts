import { isTauri as isTauriRuntime } from "@tauri-apps/api/core";

export type Platform = "web" | "windows" | "android";

/** Deduce la plataforma a partir de si corre dentro de Tauri y del agente de usuario. */
export function platformFrom(insideTauri: boolean, userAgent: string): Platform {
  if (!insideTauri) return "web";
  return /android/i.test(userAgent) ? "android" : "windows";
}

/** Indica si la app corre dentro de Tauri (Windows o Android). */
export function isTauri(): boolean {
  return typeof window !== "undefined" && isTauriRuntime();
}

/** Plataforma en la que corre la app. */
export function platform(): Platform {
  return platformFrom(isTauri(), typeof navigator === "undefined" ? "" : navigator.userAgent);
}
