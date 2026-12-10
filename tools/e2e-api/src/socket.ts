/** Evento recibido por el WebSocket. */
export interface ReceivedEvent {
  seq: number;
  type: string;
  payload: Record<string, unknown>;
}

const WAIT_MS = 5000;

/** WebSocket de tiempo real que se autentica con `hello` (como Tauri) y guarda los eventos en orden. */
export class EventSocket {
  readonly events: ReceivedEvent[] = [];
  readonly closeCodes: number[] = [];
  private constructor(private readonly socket: WebSocket) {}

  static open(url: string, token: string): Promise<EventSocket> {
    const socket = new WebSocket(url);
    const probe = new EventSocket(socket);
    return new Promise((resolve, reject) => {
      socket.addEventListener("open", () => socket.send(JSON.stringify({ type: "hello", token })));
      socket.addEventListener("message", (message) => {
        const data = JSON.parse(String(message.data)) as Record<string, unknown>;
        if (data.type === "ready") resolve(probe);
        if (data.type === "event") probe.record(data);
      });
      socket.addEventListener("close", (event) => {
        probe.closeCodes.push(event.code);
        reject(new Error(`El WebSocket se cerró antes de estar listo (${event.code})`));
      });
      socket.addEventListener("error", () => reject(new Error(`No se pudo abrir ${url}`)));
    });
  }

  private record(data: Record<string, unknown>): void {
    const event = data.event as { type: string; payload: Record<string, unknown> };
    this.events.push({ seq: Number(data.seq), type: event.type, payload: event.payload });
  }

  /** Espera hasta tener `count` eventos; falla con lo recibido si no llegan a tiempo. */
  async waitForEvents(count: number): Promise<ReceivedEvent[]> {
    const deadline = performance.now() + WAIT_MS;
    while (this.events.length < count && performance.now() < deadline) await Bun.sleep(20);
    if (this.events.length < count) {
      throw new Error(`Faltan eventos: llegaron ${this.events.length} de ${count} (${this.types().join(", ")})`);
    }
    return this.events;
  }

  /** Espera el cierre del servidor con `code`. */
  async waitForClose(code: number): Promise<void> {
    const deadline = performance.now() + WAIT_MS;
    while (!this.closeCodes.includes(code) && performance.now() < deadline) await Bun.sleep(20);
    if (!this.closeCodes.includes(code)) throw new Error(`El WebSocket no se cerró con ${code}`);
  }

  types(): string[] {
    return this.events.map((event) => event.type);
  }

  close(): void {
    this.socket.close();
  }
}
