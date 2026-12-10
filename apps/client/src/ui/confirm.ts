import { openModal } from "./modal";

/** Opciones del diálogo de confirmación. `danger` pinta el botón en rojo y pone el foco en «Cancelar». */
export type ConfirmOptions = { title: string; message: string; confirmText: string; danger?: boolean };

const CONFIRM_VALUE = "confirmar";

type ConfirmParts = { dialog: HTMLDialogElement; title: HTMLElement; message: HTMLElement; confirm: HTMLButtonElement };

function confirmParts(): ConfirmParts | null {
  const dialog = document.getElementById("confirmar");
  if (!(dialog instanceof HTMLDialogElement)) return null;
  const title = dialog.querySelector<HTMLElement>("[data-titulo]");
  const message = dialog.querySelector<HTMLElement>("[data-mensaje]");
  const confirm = dialog.querySelector("[data-confirmar]");
  if (!title || !message || !(confirm instanceof HTMLButtonElement)) return null;
  return { dialog, title, message, confirm };
}

function fill(parts: ConfirmParts, options: ConfirmOptions): void {
  parts.title.textContent = options.title;
  parts.message.textContent = options.message;
  parts.confirm.textContent = options.confirmText;
  parts.confirm.classList.toggle("btn-error", options.danger === true);
  parts.confirm.classList.toggle("btn-primary", options.danger !== true);
  parts.confirm.toggleAttribute("autofocus", options.danger !== true);
  parts.dialog.returnValue = "";
}

/** Pide confirmación con el diálogo de la página. Resuelve `true` solo si se pulsa el botón de confirmar. */
export function confirmAction(options: ConfirmOptions): Promise<boolean> {
  const parts = confirmParts();
  if (!parts) return Promise.resolve(false);
  fill(parts, options);
  const opener = document.activeElement;
  return new Promise((resolve) => {
    parts.dialog.addEventListener("close", () => resolve(parts.dialog.returnValue === CONFIRM_VALUE), { once: true });
    openModal(parts.dialog, opener);
  });
}
