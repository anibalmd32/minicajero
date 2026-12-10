import type { FieldErrors } from "../../api/api-error";
import { type FormField, fieldsNamed } from "./form-values";

const INVALID_CLASSES = ["input-error", "select-error", "textarea-error"];

function messageSlot(form: HTMLFormElement, name: string): HTMLElement | null {
  return form.querySelector<HTMLElement>(`[data-error-for="${CSS.escape(name)}"]`);
}

function setFieldState(fields: FormField[], invalid: boolean): void {
  for (const field of fields) {
    for (const className of INVALID_CLASSES) field.classList.toggle(className, invalid);
    if (invalid) field.setAttribute("aria-invalid", "true");
    else field.removeAttribute("aria-invalid");
  }
}

/** Quita el error de un campo o de todo el formulario. */
export function clearFieldErrors(form: HTMLFormElement, name?: string): void {
  const slots = name ? [messageSlot(form, name)] : [...form.querySelectorAll<HTMLElement>("[data-error-for]")];
  for (const slot of slots) {
    if (!slot) continue;
    slot.textContent = "";
    slot.classList.add("hidden");
    setFieldState(fieldsNamed(form, slot.dataset.errorFor ?? ""), false);
  }
}

/** Muestra cada error junto a su campo y enfoca el primero. Devuelve los mensajes sin campo donde mostrarse. */
export function showFieldErrors(form: HTMLFormElement, errors: FieldErrors): string[] {
  clearFieldErrors(form);
  const unmatched: string[] = [];
  let first: FormField | undefined;
  for (const [name, message] of Object.entries(errors)) {
    const fields = fieldsNamed(form, name);
    const slot = messageSlot(form, name);
    if (fields.length === 0 || !slot) {
      unmatched.push(message);
      continue;
    }
    setFieldState(fields, true);
    slot.textContent = message;
    slot.classList.remove("hidden");
    first ??= fields[0];
  }
  first?.focus();
  return unmatched;
}
