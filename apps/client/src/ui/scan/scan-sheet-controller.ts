import { createScanner, type ScanKind, type Scanner } from "../../platform/scanner";
import { openModal } from "../modal";
import { renderCameraView } from "./scan-camera-view";
import { ScanDeduplicator } from "./scan-deduplicator";
import { ScanFeedback } from "./scan-feedback";
import { pushScan, resolveScan, type ScanEntry, scanTone } from "./scan-history";
import { renderScanHistory } from "./scan-history-view";
import { type ScanHandler, type ScanOutcome, ScanQueue } from "./scan-queue";
import type { ScanSheetElements } from "./scan-sheet-elements";

const SEARCHING_TEXT = "Buscando…";
const NO_HANDLER: ScanHandler = async () => ({ status: "no-target", message: "" });

/** Vista de cámara: lee códigos sin duplicarlos, los aplica en orden y enseña el resultado de cada uno. */
export class ScanSheetController {
  private readonly scanner: Scanner;
  private readonly dedup = new ScanDeduplicator();
  private readonly feedback = new ScanFeedback();
  private readonly queue = new ScanQueue(
    (code) => this.handler(code),
    (id, outcome) => this.settle(id, outcome),
    () => crypto.randomUUID(),
  );
  private handler: ScanHandler = NO_HANDLER;
  private entries: ScanEntry[] = [];
  private generation = 0;

  constructor(
    private readonly elements: ScanSheetElements,
    kind: ScanKind,
  ) {
    this.scanner = createScanner(elements.video, kind);
  }

  /** Abre la vista y la cámara; cada código se aplica con `handler`. */
  open(handler: ScanHandler, opener: HTMLElement): void {
    this.handler = handler;
    this.feedback.unlock();
    openModal(this.elements.dialog, opener);
    this.show(this.entries);
    void this.startCamera();
  }

  /** Enciende la cámara (o muestra por qué no se pudo). */
  async startCamera(): Promise<void> {
    const run = ++this.generation;
    renderCameraView(this.elements, { kind: "starting" });
    const problem = await this.scanner.start((code) => this.onCode(code));
    if (run !== this.generation || !this.elements.dialog.open) return this.scanner.stop();
    const torch = this.scanner.hasTorch() ? false : null;
    renderCameraView(this.elements, problem ? { kind: "problem", problem } : { kind: "running", torch });
  }

  /** Apaga la cámara y olvida los códigos a la vista. */
  pauseCamera(): void {
    this.generation++;
    this.scanner.stop();
    this.dedup.reset();
  }

  /** Enciende o apaga la linterna. */
  async toggleTorch(): Promise<void> {
    renderCameraView(this.elements, { kind: "running", torch: await this.scanner.toggleTorch() });
  }

  private show(entries: ScanEntry[]): void {
    this.entries = entries;
    renderScanHistory(this.elements, entries);
  }

  private onCode(code: string): void {
    if (!this.elements.dialog.open || !this.dedup.accept(code, performance.now())) return;
    const id = this.queue.push(code);
    if (id) this.show(pushScan(this.entries, { id, code, tone: "pending", message: SEARCHING_TEXT, at: Date.now() }));
  }

  private settle(id: string, outcome: ScanOutcome): void {
    const tone = scanTone(outcome.status);
    this.show(resolveScan(this.entries, id, tone, outcome.message) ?? this.entries);
    this.feedback.play(tone === "success" ? "success" : "error");
    if (outcome.close) this.closeThen(outcome.after);
  }

  private closeThen(after: (() => void) | undefined): void {
    this.queue.clear();
    if (after) this.elements.dialog.addEventListener("close", after, { once: true });
    this.elements.dialog.close();
  }
}
