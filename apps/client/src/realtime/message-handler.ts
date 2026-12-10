import type { ServerMessage } from "../api/generated/ServerMessage";
import type { ConnectionDeps, SocketLike } from "./connection-types";

/** Aplica un mensaje del servidor: avanza el cursor, reparte el evento o pide recargar. */
export function handleServerMessage(message: ServerMessage, socket: SocketLike, deps: ConnectionDeps): void {
  switch (message.type) {
    case "ready":
      if (deps.cursor.current() === null) deps.cursor.advance(message.seq);
      deps.resetDelay();
      deps.setState("live");
      return;
    case "event":
      if (deps.cursor.advance(message.seq)) {
        deps.bus.emit(message.event, { seq: message.seq, createdAt: message.created_at });
      }
      return;
    case "resync":
      deps.cursor.advance(message.seq);
      deps.bus.emitResync();
      return;
    case "ping":
      socket.send(JSON.stringify({ type: "pong" }));
  }
}
