/** Valores de un formulario: nombre del campo → texto recortado (las contraseñas, tal cual se escribieron). */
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

/** Decide si el valor de un campo se recorta: las contraseñas no, un espacio puede ser parte de ellas. */
export function fieldValue(value: string, isPassword: boolean): string {
  return isPassword ? value : value.trim();
}

/** Lee los campos con nombre como texto recortado. Las casillas sin marcar no aparecen. */
export function formValues(form: HTMLFormElement): FormValues {
  const passwords = new Set([...form.querySelectorAll<HTMLInputElement>("input[type=password]")].map((i) => i.name));
  const values: FormValues = {};
  for (const [name, value] of new FormData(form)) {
    if (typeof value === "string") values[name] = fieldValue(value, passwords.has(name));
  }
  return values;
}
