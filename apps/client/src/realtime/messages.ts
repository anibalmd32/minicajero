import type { ServerMessage } from "../api/generated/ServerMessage";

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null;
}

function hasSeq(value: Record<string, unknown>): boolean {
  return Number.isSafeInteger(value.seq) && Number(value.seq) >= 0;
}

function isEvent(value: unknown): boolean {
  return isRecord(value) && typeof value.type === "string" && isRecord(value.payload);
}

function isServerMessage(value: unknown): value is ServerMessage {
  if (!isRecord(value)) return false;
  if (value.type === "ping") return true;
  if (value.type === "ready" || value.type === "resync") return hasSeq(value);
  return value.type === "event" && hasSeq(value) && isEvent(value.event) && typeof value.created_at === "string";
}

/** Lee un mensaje del servidor; `null` si no es JSON o no sigue el protocolo. */
export function parseServerMessage(data: unknown): ServerMessage | null {
  if (typeof data !== "string") return null;
  try {
    const parsed: unknown = JSON.parse(data);
    return isServerMessage(parsed) ? parsed : null;
  } catch {
    return null;
  }
}
