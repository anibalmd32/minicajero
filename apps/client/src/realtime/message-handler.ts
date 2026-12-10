import type { ServerMessage } from "../api/generated/ServerMessage";
import type { ConnectionDeps, SocketLike } from "./connection-types";

function onReady(seq: number, deps: ConnectionDeps): void {
  if (deps.cursor.current() === null) deps.cursor.advance(seq);
  deps.resetDelay();
  deps.setState("live");
  if (deps.cursor.takeFreshStart()) deps.bus.emitResync();
}

/**
 * Aplica un mensaje del servidor: avanza el cursor, reparte el evento o pide recargar. Una pestaña sin cursor
 * propio pide recargar al conectar, porque la página cargó sus datos antes de abrir la conexión. `resync` fija el
 * cursor en el `seq` del servidor aunque sea menor: el cursor guardado ya no vale.
 */
export function handleServerMessage(message: ServerMessage, socket: SocketLike, deps: ConnectionDeps): void {
  switch (message.type) {
    case "ready":
      onReady(message.seq, deps);
      return;
    case "event":
      if (deps.cursor.advance(message.seq)) {
        deps.bus.emit(message.event, { seq: message.seq, createdAt: message.created_at });
      }
      return;
    case "resync":
      deps.cursor.reset(message.seq);
      deps.cursor.takeFreshStart();
      deps.bus.emitResync();
      return;
    case "ping":
      socket.send(JSON.stringify({ type: "pong" }));
  }
}
