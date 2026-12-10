import { callApi } from "./client";
import type { HealthBody } from "./generated/HealthBody";
import { NO_RETRY_POLICY } from "./retry-policy";

export type { AppEnv } from "./generated/AppEnv";
export type { HealthBody } from "./generated/HealthBody";
export type { HealthStatus } from "./generated/HealthStatus";

/** Estado del servidor, en un solo intento. Lanza `ApiError` 503 si la base de datos no responde. */
export async function getHealth(): Promise<HealthBody> {
  return (await callApi<HealthBody>({ method: "GET", path: "/health", retry: NO_RETRY_POLICY })).data;
}
