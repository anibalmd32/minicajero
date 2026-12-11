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

/** Campos cuyo texto ya no es el que se mostró: los que el usuario cambió y aún no guardó. */
export function editedFields(shown: ReadonlyMap<string, string>, current: (name: string) => string): Set<string> {
  const names = new Set<string>();
  for (const [name, text] of shown) if (current(name) !== text) names.add(name);
  return names;
}

/**
 * Sigue qué campos cambió el usuario respecto de lo último que llegó del servidor. Solo esos se guardan, y solo
 * esos se protegen de un cambio que llega de otro dispositivo. Un campo con el foco pero sin tocar no cuenta: si no,
 * se quedaría con un valor viejo que el siguiente guardado devolvería al servidor.
 */
export function trackFields(form: HTMLFormElement) {
  const shown = new Map<string, string>();
  const show = (name: string, text: string) => {
    shown.set(name, text);
    setFieldText(form, name, text);
  };
  const edited = () => editedFields(shown, (name) => fieldText(form, name));
  return { show, edited };
}

/** Campos de un formulario seguido. */
export type TrackedFields = ReturnType<typeof trackFields>;
