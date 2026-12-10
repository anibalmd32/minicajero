function spinnerOf(button: HTMLButtonElement): HTMLElement {
  const existing = button.querySelector<HTMLElement>(".loading");
  if (existing) return existing;
  const spinner = document.createElement("span");
  spinner.className = "loading loading-spinner loading-sm hidden";
  spinner.setAttribute("aria-hidden", "true");
  button.prepend(spinner);
  return spinner;
}

/** Deshabilita el botón y muestra su spinner mientras `busy` es `true`. */
export function setButtonBusy(button: HTMLButtonElement, busy: boolean): void {
  spinnerOf(button).classList.toggle("hidden", !busy);
  button.disabled = busy;
  if (busy) button.setAttribute("aria-busy", "true");
  else button.removeAttribute("aria-busy");
}

/** Ejecuta la tarea con el botón ocupado y lo restaura siempre al terminar. */
export async function withBusyButton<T>(button: HTMLButtonElement, task: () => Promise<T>): Promise<T> {
  setButtonBusy(button, true);
  try {
    return await task();
  } finally {
    setButtonBusy(button, false);
  }
}
