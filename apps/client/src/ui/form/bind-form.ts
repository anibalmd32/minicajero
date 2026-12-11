import { ApiError, errorMessage } from "../../api/api-error";
import { isModalBusy } from "../modal";
import { showToast } from "../toast";
import { withBusyButton } from "./busy-button";
import { clearFieldErrors, showFieldErrors } from "./field-errors";
import { type FormValues, formValues, isFormField } from "./form-values";

/**
 * Promesa que nunca termina. Devuélvela tras navegar a otra página para que el formulario siga ocupado hasta que
 * la página se descargue: así un segundo clic no repite el envío.
 */
export function leavingPage(): Promise<never> {
  return new Promise<never>(() => undefined);
}

/** Lo que hace el formulario al enviarse. Si lanza, sus errores se muestran en el formulario. */
export type SubmitHandler = (values: FormValues, form: HTMLFormElement) => Promise<void>;

function submitButton(form: HTMLFormElement, event: SubmitEvent): HTMLButtonElement | null {
  if (event.submitter instanceof HTMLButtonElement) return event.submitter;
  return form.querySelector<HTMLButtonElement>("button[type=submit]");
}

function showFormMessage(form: HTMLFormElement, message: string): void {
  const slot = form.querySelector<HTMLElement>("[data-form-error]");
  if (!slot) {
    if (message !== "") showToast(message, "error");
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
 * Mientras un formulario del modal guarda, el modal no se cierra con Esc ni con el fondo: el resultado (o el error)
 * tiene que verse en el modal que lo pidió. «Cancelar» lo respeta a través de `closeModalOf`.
 */
function keepOpenWhileBusy(dialog: HTMLDialogElement): void {
  if (dialog.dataset.guardaAbierto === "true") return;
  dialog.dataset.guardaAbierto = "true";
  const blockWhileBusy = (event: Event) => {
    if (isModalBusy(dialog)) event.preventDefault();
  };
  dialog.addEventListener("cancel", blockWhileBusy);
  dialog.addEventListener(
    "submit",
    (event) => {
      if (event.target instanceof HTMLFormElement && event.target.method === "dialog") blockWhileBusy(event);
    },
    true,
  );
}

function busyMarker(dialog: HTMLDialogElement | null): (busy: boolean) => void {
  if (!dialog) return () => undefined;
  keepOpenWhileBusy(dialog);
  return (busy) => {
    if (busy) dialog.dataset.ocupado = "true";
    else delete dialog.dataset.ocupado;
  };
}

/**
 * Conecta el envío (Enter o botón): evita envíos dobles, pone el botón con spinner, limpia y muestra los
 * errores del servidor. Al editar un campo con error se quita su marca, y `form.reset()` los quita todos.
 */
export function bindForm(form: HTMLFormElement, onSubmit: SubmitHandler): void {
  let submitting = false;
  const setBusy = busyMarker(form.closest("dialog"));
  form.noValidate = true;
  form.addEventListener("input", (event) => {
    if (event.target instanceof Element && isFormField(event.target)) clearFieldErrors(form, event.target.name);
  });
  form.addEventListener("reset", () => {
    clearFieldErrors(form);
    showFormMessage(form, "");
  });
  form.addEventListener("submit", async (event) => {
    event.preventDefault();
    if (submitting) return;
    submitting = true;
    setBusy(true);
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
      setBusy(false);
    }
  });
}
