import { qrSvgElement } from "./qr-element";

/** Estados del modal de vínculo. */
export type LinkModalState = "cargando" | "lleno" | "error" | "listo";

/** Partes del modal de vínculo que cambia el código. */
export class LinkModalView {
  constructor(readonly dialog: HTMLDialogElement) {}

  show(state: LinkModalState): void {
    for (const block of this.dialog.querySelectorAll<HTMLElement>("[data-vinculo-estado]")) {
      block.classList.toggle("hidden", block.dataset.vinculoEstado !== state);
    }
  }

  showMessage(state: "lleno" | "error", message: string): void {
    this.setText(`[data-vinculo-${state}]`, message);
    this.show(state);
  }

  showCode(code: string, url: string): void {
    const formatted = code.length === 8 ? `${code.slice(0, 4)}-${code.slice(4)}` : code;
    this.dialog
      .querySelector("[data-vinculo-qr]")
      ?.replaceChildren(qrSvgElement(url, `Código QR para vincular: ${formatted}`));
    this.setText("[data-vinculo-codigo]", formatted);
    this.setText("[data-vinculo-codigo-paso]", formatted);
    this.show("listo");
  }

  showCountdown(text: string): void {
    this.setText("[data-vinculo-vence]", text);
  }

  private setText(selector: string, text: string): void {
    const element = this.dialog.querySelector(selector);
    if (element) element.textContent = text;
  }
}
