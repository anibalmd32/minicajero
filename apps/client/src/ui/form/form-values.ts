/** Valores de un formulario: nombre del campo → texto recortado. */
export type FormValues = Record<string, string>;

/** Campo de formulario con nombre. */
export type FormField = HTMLInputElement | HTMLSelectElement | HTMLTextAreaElement;

/** Indica si el elemento es un campo de formulario. */
export function isFormField(element: Element): element is FormField {
  return (
    element instanceof HTMLInputElement ||
    element instanceof HTMLSelectElement ||
    element instanceof HTMLTextAreaElement
  );
}

/** Campos del formulario con ese nombre. */
export function fieldsNamed(form: HTMLFormElement, name: string): FormField[] {
  return [...form.querySelectorAll(`[name="${CSS.escape(name)}"]`)].filter(isFormField);
}

/** Lee los campos con nombre como texto recortado. Las casillas sin marcar no aparecen. */
export function formValues(form: HTMLFormElement): FormValues {
  const values: FormValues = {};
  for (const [name, value] of new FormData(form)) {
    if (typeof value === "string") values[name] = value.trim();
  }
  return values;
}
