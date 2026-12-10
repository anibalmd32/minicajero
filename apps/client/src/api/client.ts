import { deviceSession } from "../platform/device-session";
import { isTauri } from "../platform/runtime";
import { isServerUnreachable } from "./api-error";
import { apiBaseUrl } from "./api-url";
import { DEFAULT_RETRY_POLICY } from "./retry-policy";
import { reportServerStatus } from "./server-status";
import { type ApiCall, type ApiResponse, createTransport } from "./transport";

const transport = createTransport({
  fetch: (url, init) => fetch(url, init),
  baseUrl: apiBaseUrl(),
  credentials: isTauri() ? "omit" : "include",
  token: () => deviceSession.read(),
  newKey: () => crypto.randomUUID(),
  sleep: (ms) => new Promise((resolve) => window.setTimeout(resolve, ms)),
  retry: DEFAULT_RETRY_POLICY,
});

/** Llama a la API y avisa si el servidor dejó de estar, o volvió a estar, al alcance. */
export async function callApi<T>(call: ApiCall): Promise<ApiResponse<T>> {
  try {
    const response = await transport<T>(call);
    reportServerStatus(true);
    return response;
  } catch (error) {
    reportServerStatus(!isServerUnreachable(error));
    throw error;
  }
}
