/** Muestra una página privada cuando el servidor confirmó la sesión: hasta entonces el CSS la deja oculta. */
export function revealPrivatePage(): void {
  document.body.dataset.sesion = "confirmada";
}
