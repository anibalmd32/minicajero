import { ApiError, errorMessage } from "../../api/api-error";
import { showToast } from "../toast";
import { withBusyButton } from "./busy-button";
import { clearFieldErrors, showFieldErrors } from "./field-errors";
import { type FormValues, formValues, isFormField } from "./form-values";

/** Lo que hace el formulario al enviarse. Si lanza, sus errores se muestran en el formulario. */
export type SubmitHandler = (values: FormValues, form: HTMLFormElement) => Promise<void>;

function submitButton(form: HTMLFormElement, event: SubmitEvent): HTMLButtonElement | null {
  if (event.submitter instanceof HTMLButtonElement) return event.submitter;
  return form.querySelector<HTMLButtonElement>("button[type=submit]");
}

function showFormMessage(form: HTMLFormElement, message: string): void {
  const slot = form.querySelector<HTMLElement>("[data-form-error]");
  if (!slot) {
    showToast(message, "error");
    return;
  }
  slot.textContent = message;
  slot.classList.toggle("hidden", message === "");
}

/** Muestra un error en el formulario: junto a cada campo si trae `details`, y el resto arriba del formulario. */
export function reportFormError(form: HTMLFormElement, error: unknown): void {
  const unmatched = error instanceof ApiError && error.hasFieldErrors ? showFieldErrors(form, error.details) : [];
  const fieldErrorsShown = error instanceof ApiError && error.hasFieldErrors && unmatched.length === 0;
  showFormMessage(form, fieldErrorsShown ? "" : [errorMessage(error), ...unmatched].join(". "));
}

/**
 * Conecta el envío (Enter o botón): evita envíos dobles, pone el botón con spinner, limpia y muestra los
 * errores del servidor. Al editar un campo con error se quita su marca.
 */
export function bindForm(form: HTMLFormElement, onSubmit: SubmitHandler): void {
  let submitting = false;
  form.noValidate = true;
  form.addEventListener("input", (event) => {
    if (event.target instanceof Element && isFormField(event.target)) clearFieldErrors(form, event.target.name);
  });
  form.addEventListener("submit", async (event) => {
    event.preventDefault();
    if (submitting) return;
    submitting = true;
    clearFieldErrors(form);
    showFormMessage(form, "");
    const button = submitButton(form, event);
    const run = () => onSubmit(formValues(form), form);
    try {
      await (button ? withBusyButton(button, run) : run());
    } catch (error) {
      reportFormError(form, error);
    } finally {
      submitting = false;
    }
  });
}
