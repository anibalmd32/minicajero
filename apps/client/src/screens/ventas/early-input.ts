/**
 * Lo que el lector USB escribe antes de que la pantalla esté lista (la sesión aún carga): el formulario no se
 * envía (recargaría la página) y el Enter se recuerda para atenderlo en cuanto la búsqueda funcione.
 */
export function holdEarlyInput(form: HTMLFormElement, input: HTMLInputElement): () => void {
  let pendingEnter = false;
  form.addEventListener("submit", (event) => event.preventDefault());
  const remember = (event: KeyboardEvent) => {
    if (event.key !== "Enter") return;
    event.preventDefault();
    pendingEnter = true;
  };
  input.addEventListener("keydown", remember);
  return () => {
    input.removeEventListener("keydown", remember);
    if (pendingEnter && input.value.trim() !== "") input.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter" }));
    else if (input.value.trim() !== "") input.dispatchEvent(new Event("input"));
  };
}
