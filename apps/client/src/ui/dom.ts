/** Busca un elemento del tipo indicado y falla con un mensaje claro si la página no lo tiene. */
export function requiredElement<T extends Element>(root: ParentNode, selector: string, type: abstract new () => T): T {
  const element = root.querySelector(selector);
  if (!(element instanceof type)) throw new Error(`Falta el elemento ${selector}`);
  return element;
}

/** Pone el texto de un descendiente, si existe. Nunca interpreta HTML. */
export function setText(root: ParentNode, selector: string, text: string): void {
  const element = root.querySelector(selector);
  if (element) element.textContent = text;
}

/** Copia el contenido de una plantilla y devuelve su primer elemento. */
export function cloneTemplate<T extends Element>(template: HTMLTemplateElement, type: abstract new () => T): T {
  const element = template.content.firstElementChild?.cloneNode(true);
  if (!(element instanceof type)) throw new Error(`La plantilla #${template.id} no tiene el elemento esperado`);
  return element;
}

/** Elemento `[data-id]` de un contenedor. */
export function keyedElement(container: ParentNode, id: string): HTMLElement | null {
  return container.querySelector<HTMLElement>(`[data-id="${CSS.escape(id)}"]`);
}

/** Cambia el elemento `[data-id]` por otro sin perder el foco de su acción `[data-accion]`. */
export function replaceKeyed(container: HTMLElement, id: string, next: HTMLElement): void {
  const current = keyedElement(container, id);
  if (!current) return;
  const active = document.activeElement;
  const action = active instanceof HTMLElement && current.contains(active) ? active.dataset.accion : undefined;
  current.replaceWith(next);
  if (action) next.querySelector<HTMLElement>(`[data-accion="${action}"]`)?.focus();
}
