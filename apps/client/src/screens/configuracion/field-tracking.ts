import { fieldsNamed } from "../../ui/form/form-values";

/** Valor de un campo por su nombre (el marcado, si son radios). */
export function fieldText(form: HTMLFormElement, name: string): string {
  const fields = fieldsNamed(form, name);
  const radios = fields.filter(
    (field): field is HTMLInputElement => field instanceof HTMLInputElement && field.type === "radio",
  );
  if (radios.length > 0) return radios.find((radio) => radio.checked)?.value ?? "";
  return fields[0]?.value ?? "";
}

function setFieldText(form: HTMLFormElement, name: string, text: string): void {
  for (const field of fieldsNamed(form, name)) {
    if (field instanceof HTMLInputElement && field.type === "radio") field.checked = field.value === text;
    else field.value = text;
  }
}

/**
 * Sigue qué campos está editando el usuario: el que tiene el foco y los que cambió y aún no guardó. Así un cambio
 * que llega de otro dispositivo no pisa lo que se escribe.
 */
export function trackFields(form: HTMLFormElement) {
  const shown = new Map<string, string>();
  const show = (name: string, text: string) => {
    shown.set(name, text);
    setFieldText(form, name, text);
  };
  const editing = (): Set<string> => {
    const names = new Set<string>();
    for (const [name, text] of shown) if (fieldText(form, name) !== text) names.add(name);
    const active = document.activeElement;
    if (active instanceof HTMLElement && form.contains(active) && "name" in active) names.add(String(active.name));
    return names;
  };
  const markSaved = () => {
    for (const name of shown.keys()) shown.set(name, fieldText(form, name));
  };
  return { show, editing, markSaved };
}

/** Campos de un formulario seguido. */
export type TrackedFields = ReturnType<typeof trackFields>;
