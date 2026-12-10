import type { Event } from "../api/generated/Event";

export type { Event } from "../api/generated/Event";

/** Tipo de un evento del negocio, p. ej. `"stock.moved"`. */
export type EventType = Event["type"];
/** Contenido de un evento según su tipo. */
export type PayloadOf<T extends EventType> = Extract<Event, { type: T }>["payload"];
/** Datos del libro que acompañan a cada evento. */
export type EventMeta = { seq: number; createdAt: string };
/** Manejador de un tipo de evento. */
export type EventHandler<T extends EventType> = (payload: PayloadOf<T>, meta: EventMeta) => void;

type AnyHandler = (payload: unknown, meta: EventMeta) => void;

/** Bus de eventos del negocio y de la señal interna `resync`. */
export function createEventBus() {
  const handlers = new Map<EventType, Set<AnyHandler>>();
  const resyncHandlers = new Set<() => void>();
  return {
    on<T extends EventType>(type: T, handler: EventHandler<T>): () => void {
      const set = handlers.get(type) ?? new Set<AnyHandler>();
      handlers.set(type, set);
      const entry = handler as AnyHandler;
      set.add(entry);
      return () => set.delete(entry);
    },
    onResync(handler: () => void): () => void {
      resyncHandlers.add(handler);
      return () => resyncHandlers.delete(handler);
    },
    emit(event: Event, meta: EventMeta): void {
      for (const handler of handlers.get(event.type) ?? []) handler(event.payload, meta);
    },
    emitResync(): void {
      for (const handler of resyncHandlers) handler();
    },
  };
}

/** Bus de eventos del negocio. */
export type EventBus = ReturnType<typeof createEventBus>;

const appBus = createEventBus();

/** Se suscribe a un tipo de evento del negocio. Devuelve la función para cancelar. */
export function onEvent<T extends EventType>(type: T, handler: EventHandler<T>): () => void {
  return appBus.on(type, handler);
}

/** Se suscribe al aviso de recargar los datos: el servidor no pudo reenviar todos los eventos perdidos. */
export function onResync(handler: () => void): () => void {
  return appBus.onResync(handler);
}

/** Bus de la app, para la conexión. */
export function appEventBus(): EventBus {
  return appBus;
}

/** Todos los tipos de evento del libro. */
export const EVENT_TYPES = [
  "device.linked",
  "device.revoked",
  "settings.changed",
  "rate.changed",
  "customer.changed",
  "product.changed",
  "stock.moved",
  "invoice.created",
  "invoice.voided",
  "payment.created",
  "payment.deleted",
  "data.imported",
] as const satisfies readonly EventType[];
