import type { ScanStatus } from "./scan-status";

/**
 * Resultado de aplicar un código en la pantalla. `close` cierra la cámara y `after` corre ya cerrada (p. ej. para
 * abrir un formulario sin que el foco vuelva al botón «Escanear»).
 */
export type ScanOutcome = { status: ScanStatus; message: string; close?: boolean; after?: () => void };

/** Aplica un código en la pantalla y dice qué pasó. */
export type ScanHandler = (code: string) => Promise<ScanOutcome>;

/** Cuántos códigos pueden esperar turno; los demás se descartan para no aplicar una ráfaga vieja. */
export const MAX_WAITING_SCANS = 5;

type Job = { id: string; code: string };

const FAILED: ScanOutcome = { status: "error", message: "No se pudo aplicar el código. Inténtalo de nuevo." };

/**
 * Aplica los códigos de uno en uno y en orden: dos lecturas seguidas nunca tocan la venta a la vez. Un código que ya
 * espera turno o se está aplicando no se vuelve a encolar.
 */
export class ScanQueue {
  private readonly waiting: Job[] = [];
  private current: Job | null = null;

  constructor(
    private readonly handle: ScanHandler,
    private readonly report: (id: string, outcome: ScanOutcome) => void,
    private readonly nextId: () => string,
  ) {}

  /** Encola un código y devuelve su id, o `null` si se descartó. */
  push(code: string): string | null {
    const known = this.current?.code === code || this.waiting.some((job) => job.code === code);
    if (known || this.waiting.length >= MAX_WAITING_SCANS) return null;
    const job = { id: this.nextId(), code };
    this.waiting.push(job);
    void this.drain();
    return job.id;
  }

  /** Descarta los códigos que esperan turno. */
  clear(): void {
    this.waiting.length = 0;
  }

  private async drain(): Promise<void> {
    while (this.current === null) {
      const job = this.waiting.shift();
      if (!job) return;
      this.current = job;
      const outcome = await this.handle(job.code).catch(() => FAILED);
      this.current = null;
      this.report(job.id, outcome);
    }
  }
}
