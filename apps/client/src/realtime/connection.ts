import { closeAction } from "./close-codes";
import type { Connection, ConnectionDeps, SocketLike } from "./connection-types";
import { handleServerMessage } from "./message-handler";
import { parseServerMessage } from "./messages";

const CLIENT_CLOSE = 1000;

/**
 * Conexión en vivo con el libro de eventos: abre desde el cursor, envía `hello` con el token en Tauri, reconecta
 * con espera creciente y aleatoria y se rinde ante una sesión revocada, el límite de conexiones o un origen
 * no permitido. Si el servidor calla más de `idleTimeoutMs`, da la conexión por caída.
 */
class RealtimeConnection implements Connection {
  private socket: SocketLike | null = null;
  private retryTimer: number | null = null;
  private idleTimer: number | null = null;
  private stopped = true;

  constructor(private readonly deps: ConnectionDeps) {}

  start(): void {
    this.stopped = false;
    this.deps.setState("connecting");
    this.open();
  }

  retryNow(): void {
    if (this.stopped || this.socket !== null) return;
    this.clearRetry();
    this.open();
  }

  disconnect(): void {
    this.socket?.close(CLIENT_CLOSE);
  }

  stop(): void {
    this.stopped = true;
    this.clearRetry();
    this.socket?.close(CLIENT_CLOSE);
  }

  private open(): void {
    const socket = this.deps.createSocket(this.deps.url(this.deps.cursor.current()));
    this.socket = socket;
    socket.addEventListener("open", () => void this.onOpen(socket));
    socket.addEventListener("message", (event) => this.onMessage(socket, event.data));
    socket.addEventListener("close", (event) => this.onClose(socket, event.code ?? CLIENT_CLOSE));
  }

  private async onOpen(socket: SocketLike): Promise<void> {
    this.armIdle(socket);
    const token = await this.deps.helloToken();
    if (token !== null) socket.send(JSON.stringify({ type: "hello", token }));
  }

  private onMessage(socket: SocketLike, data: unknown): void {
    this.armIdle(socket);
    const message = parseServerMessage(data);
    if (message) handleServerMessage(message, socket, this.deps);
  }

  private onClose(socket: SocketLike, code: number): void {
    if (socket !== this.socket) return;
    this.socket = null;
    if (this.idleTimer !== null) this.deps.clearTimer(this.idleTimer);
    if (this.stopped) return;
    const action = closeAction(code);
    if (action === "retry") this.schedule();
    else this.deps.setState(action === "too-many" ? "too-many" : "offline");
    if (action === "revoked") this.deps.onRevoked();
  }

  private armIdle(socket: SocketLike): void {
    if (this.idleTimer !== null) this.deps.clearTimer(this.idleTimer);
    this.idleTimer = this.deps.setTimer(() => socket.close(CLIENT_CLOSE), this.deps.idleTimeoutMs);
  }

  private schedule(): void {
    this.deps.setState("reconnecting");
    this.retryTimer = this.deps.setTimer(() => {
      this.retryTimer = null;
      this.open();
    }, this.deps.nextDelay());
  }

  private clearRetry(): void {
    if (this.retryTimer !== null) this.deps.clearTimer(this.retryTimer);
    this.retryTimer = null;
  }
}

/** Crea la conexión en vivo; empieza al llamar a `start()`. */
export function createConnection(deps: ConnectionDeps): Connection {
  return new RealtimeConnection(deps);
}
