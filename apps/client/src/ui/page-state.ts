import { setText } from "./dom";

/** Bloque visible de una página de detalle. */
export type PageView = "loading" | "error" | "content";

/** Error de una página de detalle: qué pasó, qué hacer y si «Reintentar» tiene sentido. */
export type PageProblem = { title: string; text: string; canRetry: boolean };

/** Muestra un solo bloque de `PageState.astro`. */
export function showPageView(root: HTMLElement, view: PageView): void {
  root.dataset.vista = view;
  for (const block of root.querySelectorAll<HTMLElement>(":scope > [data-bloque]")) {
    block.classList.toggle("hidden", block.dataset.bloque !== view);
  }
}

/** Muestra el error con su título y texto; oculta «Reintentar» si no sirve (identificador inválido). */
export function showPageProblem(root: HTMLElement, problem: PageProblem): void {
  setText(root, "[data-estado-titulo]", problem.title);
  setText(root, "[data-estado-texto]", problem.text);
  root.querySelector("[data-estado-reintentar]")?.classList.toggle("hidden", !problem.canRetry);
  showPageView(root, "error");
}
