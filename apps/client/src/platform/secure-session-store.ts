import { invoke } from "@tauri-apps/api/core";
import type { SessionStore } from "./session-store";

/** Almacén seguro del sistema por los comandos de Tauri (Administrador de credenciales en Windows). */
export const SECURE_SESSION_STORE: SessionStore = {
  read: () => invoke<string | null>("session_token_read"),
  save: (token) => invoke<void>("session_token_save", { token }),
  clear: () => invoke<void>("session_token_clear"),
};
