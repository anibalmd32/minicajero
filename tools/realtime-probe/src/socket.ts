/** WebSocket de la sonda con todo lo que recibió. */
export interface ProbeSocket {
  socket: WebSocket;
  messages: string[];
  closeCodes: number[];
}

/** WebSocket de tiempo real que se autentica con `hello` (como Tauri), imprime y guarda lo que recibe. */
export function openProbeSocket(url: string, token: string, label: string): Promise<ProbeSocket> {
  return new Promise((resolve, reject) => {
    const socket = new WebSocket(url);
    const probe: ProbeSocket = { socket, messages: [], closeCodes: [] };
    const started = performance.now();
    const stamp = () => `${((performance.now() - started) / 1000).toFixed(2)} s`;
    socket.addEventListener("open", () => socket.send(JSON.stringify({ type: "hello", token })));
    socket.addEventListener("message", (message) => {
      const data = String(message.data);
      probe.messages.push(data);
      console.log(`[${label} ${stamp()}] ${data}`);
      if (data.includes('"type":"ready"')) resolve(probe);
    });
    socket.addEventListener("close", (event) => {
      probe.closeCodes.push(event.code);
      console.log(`[${label} ${stamp()}] cerrado ${event.code} ${event.reason}`);
      reject(new Error(`${label} se cerró antes de estar listo`));
    });
    socket.addEventListener("error", () => reject(new Error(`${label} no pudo conectarse a ${url}`)));
  });
}

/** ¿Recibió la sonda un evento de este tipo? */
export function receivedEvent(probe: ProbeSocket, type: string): boolean {
  return probe.messages.some((message) => message.includes(`"type":"${type}"`));
}

/** Espera unos milisegundos. */
export function pause(milliseconds: number): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, milliseconds));
}
