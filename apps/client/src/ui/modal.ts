const FIELD_SELECTOR = "input:not([type=hidden]):not([disabled]), select:not([disabled]), textarea:not([disabled])";

function firstFocusTarget(dialog: HTMLDialogElement): HTMLElement | null {
  return (
    dialog.querySelector<HTMLElement>("[autofocus]") ??
    dialog.querySelector<HTMLElement>(FIELD_SELECTOR) ??
    dialog.querySelector<HTMLElement>(".modal-action button, .menu a, .menu button")
  );
}

let openSequence = 0;

/** Diálogo abierto que está arriba: el último que se abrió con `openModal` o, si no, el último de la página. */
export function topOpenDialog(): HTMLDialogElement | null {
  const open = [...document.querySelectorAll<HTMLDialogElement>("dialog[open]")];
  const order = (dialog: HTMLDialogElement) => Number(dialog.dataset.orden ?? 0);
  return open.reduce<HTMLDialogElement | null>(
    (top, dialog) => (!top || order(dialog) >= order(top) ? dialog : top),
    null,
  );
}

/** Abre un `<dialog>`: el foco va al primer campo y, al cerrar, vuelve al elemento que lo abrió. Esc cierra. */
export function openModal(dialog: HTMLDialogElement, opener: Element | null = document.activeElement): void {
  if (dialog.open) return;
  dialog.showModal();
  dialog.dataset.orden = String(++openSequence);
  firstFocusTarget(dialog)?.focus();
  dialog.addEventListener(
    "close",
    () => {
      if (opener instanceof HTMLElement && opener.isConnected) opener.focus();
    },
    { once: true },
  );
}

/** Indica si un formulario del modal está guardando: mientras tanto no se cierra. */
export function isModalBusy(dialog: HTMLDialogElement): boolean {
  return dialog.dataset.ocupado === "true";
}

/** Cierra el diálogo que contiene al elemento, salvo que esté guardando. */
export function closeModalOf(element: Element): void {
  const dialog = element.closest("dialog");
  if (dialog && !isModalBusy(dialog)) dialog.close();
}

/** Conecta los botones `data-abre-modal="<id>"` y `data-cierra-modal` de la página. */
export function bindModalTriggers(root: ParentNode = document): void {
  for (const opener of root.querySelectorAll<HTMLElement>("[data-abre-modal]")) {
    const dialog = document.getElementById(opener.dataset.abreModal ?? "");
    if (dialog instanceof HTMLDialogElement) opener.addEventListener("click", () => openModal(dialog, opener));
  }
  for (const closer of root.querySelectorAll<HTMLElement>("[data-cierra-modal]")) {
    closer.addEventListener("click", () => closeModalOf(closer));
  }
}
