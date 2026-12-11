/** Resalte breve de un elemento `.row-flash` que cambió. El CSS lo quita sin transición si se pide menos movimiento. */
export function flash(element: Element): void {
  element.classList.add("is-flashing");
  window.setTimeout(() => element.classList.remove("is-flashing"), 900);
}
