import { closeAction } from "./close-codes";
import type { Connection, ConnectionDeps, SocketLike } from "./connection-types";
import { handleServerMessage } from "./message-handler";
import { parseServerMessage } from "./messages";

const CLIENT_CLOSE = 1000;
const CONNECTION_LOST = 1006;

/**
 * Conexión en vivo con el libro de eventos: abre desde el cursor, envía `hello` con el token en Tauri, reconecta
 * con espera creciente y aleatoria y se rinde ante una sesión revocada, el límite de conexiones o un origen
 * no permitido. Si el servidor calla más de `idleTimeoutMs`, o se pierde la red, da la conexión por caída en el
 * acto, sin esperar a que el navegador termine de cerrarla.
 */
class RealtimeConnection implements Connection {
  private socket: SocketLike | null = null;
  private retryTimer: number | null = null;
  private idleTimer: number | null = null;
  private stopped = true;
  private opened = false;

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

  wake(): void {
    if (this.socket && !this.opened) this.abandon(this.socket);
    this.retryNow();
  }

  disconnect(): void {
    if (this.socket) this.abandon(this.socket);
  }

  stop(): void {
    this.stopped = true;
    this.clearRetry();
    if (this.socket) this.abandon(this.socket);
  }

  private open(): void {
    const socket = this.deps.createSocket(this.deps.url(this.deps.cursor.current()));
    this.socket = socket;
    this.opened = false;
    this.armTimeout(socket, this.deps.connectTimeoutMs);
    socket.addEventListener("open", () => void this.onOpen(socket));
    socket.addEventListener("message", (event) => this.onMessage(socket, event.data));
    socket.addEventListener("close", (event) => this.onClose(socket, event.code ?? CLIENT_CLOSE));
  }

  private async onOpen(socket: SocketLike): Promise<void> {
    if (socket === this.socket) this.opened = true;
    this.armIdle(socket);
    const token = await this.deps.helloToken();
    if (token !== null && socket === this.socket) socket.send(JSON.stringify({ type: "hello", token }));
  }

  private onMessage(socket: SocketLike, data: unknown): void {
    if (socket !== this.socket) return;
    this.armIdle(socket);
    const message = parseServerMessage(data);
    if (message) handleServerMessage(message, socket, this.deps);
  }

  private abandon(socket: SocketLike): void {
    this.onClose(socket, CONNECTION_LOST);
    socket.close(CLIENT_CLOSE);
  }

  private onClose(socket: SocketLike, code: number): void {
    if (socket !== this.socket) return;
    this.socket = null;
    if (this.idleTimer !== null) this.deps.clearTimer(this.idleTimer);
    this.idleTimer = null;
    if (this.stopped) return;
    const action = closeAction(code);
    if (action === "retry" || action === "check-session") this.schedule();
    else this.deps.setState(action === "too-many" ? "too-many" : "offline");
    if (action === "revoked") this.deps.onRevoked();
    if (action === "check-session") this.deps.onSessionDoubt();
  }

  private armIdle(socket: SocketLike): void {
    this.armTimeout(socket, this.deps.idleTimeoutMs);
  }

  private armTimeout(socket: SocketLike, ms: number): void {
    if (this.idleTimer !== null) this.deps.clearTimer(this.idleTimer);
    this.idleTimer = this.deps.setTimer(() => this.abandon(socket), ms);
  }

  private schedule(): void {
    this.deps.setState("reconnecting");
    this.retryTimer = this.deps.setTimer(() => {
      this.retryTimer = null;
      if (this.deps.isVisible()) this.open();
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
