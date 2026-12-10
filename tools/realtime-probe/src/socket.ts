/** WebSocket de tiempo real que se autentica con `hello` (como Tauri) e imprime lo que recibe. */
export function openProbeSocket(url: string, token: string, label: string): Promise<WebSocket> {
  return new Promise((resolve, reject) => {
    const socket = new WebSocket(url);
    const started = performance.now();
    const stamp = () => `${((performance.now() - started) / 1000).toFixed(2)} s`;
    socket.addEventListener("open", () => socket.send(JSON.stringify({ type: "hello", token })));
    socket.addEventListener("message", (message) => {
      const data = String(message.data);
      console.log(`[${label} ${stamp()}] ${data}`);
      if (data.includes('"type":"ready"')) resolve(socket);
    });
    socket.addEventListener("close", (event) => {
      console.log(`[${label} ${stamp()}] cerrado ${event.code} ${event.reason}`);
      reject(new Error(`${label} se cerró antes de estar listo`));
    });
    socket.addEventListener("error", () => reject(new Error(`${label} no pudo conectarse a ${url}`)));
  });
}

/** Espera unos milisegundos. */
export function pause(milliseconds: number): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, milliseconds));
}
