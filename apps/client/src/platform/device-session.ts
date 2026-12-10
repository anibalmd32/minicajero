import { isTauri } from "./runtime";
import { SECURE_SESSION_STORE } from "./secure-session-store";
import { cachedSessionStore, type SessionStore, WEB_SESSION_STORE } from "./session-store";

/** Almacén del token de este dispositivo según la plataforma. */
export const deviceSession: SessionStore = isTauri() ? cachedSessionStore(SECURE_SESSION_STORE) : WEB_SESSION_STORE;
