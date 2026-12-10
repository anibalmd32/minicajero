/** URL del WebSocket de tiempo real. Con `apiBase` vacío usa el mismo origen de la página. */
export function realtimeUrl(apiBase: string, pageOrigin: string, since: number | null): string {
  const url = new URL(`${apiBase === "" ? pageOrigin : apiBase}/api/v1/realtime`);
  url.protocol = url.protocol === "https:" ? "wss:" : "ws:";
  if (since !== null) url.searchParams.set("since", String(since));
  return url.toString();
}
