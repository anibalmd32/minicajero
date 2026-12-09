import { showToast } from "../../ui/toast";

const SIMULATED_SAVE_MS = 600;

type DialogElements = {
  dialog: HTMLDialogElement;
  form: HTMLFormElement;
  error: HTMLElement;
  submit: HTMLButtonElement;
  spinner: HTMLElement;
};

function setBusy(elements: DialogElements, busy: boolean): void {
  elements.submit.disabled = busy;
  elements.spinner.classList.toggle("hidden", !busy);
}

function showError(elements: DialogElements, message: string): void {
  elements.error.textContent = message;
  elements.error.classList.toggle("hidden", message === "");
}

function validationMessage(form: HTMLFormElement): string {
  const data = new FormData(form);
  if (String(data.get("nombre") ?? "").trim() === "") return "Escribe el nombre del cliente.";
  if (!/^\d{6,10}$/.test(String(data.get("documento") ?? "").trim())) return "El documento lleva de 6 a 10 números.";
  return "";
}

async function save(elements: DialogElements): Promise<void> {
  const message = validationMessage(elements.form);
  showError(elements, message);
  if (message) return;
  setBusy(elements, true);
  await new Promise((resolve) => window.setTimeout(resolve, SIMULATED_SAVE_MS));
  setBusy(elements, false);
  elements.dialog.close();
  elements.form.reset();
  showToast("Cliente guardado");
}

/** Conecta el botón que abre el modal de cliente con su formulario. */
export function bindCustomerDialog(elements: DialogElements, opener: HTMLButtonElement): void {
  opener.addEventListener("click", () => {
    showError(elements, "");
    elements.dialog.showModal();
    elements.form.querySelector<HTMLInputElement>("input")?.focus();
  });
  elements.form.addEventListener("submit", (event) => {
    event.preventDefault();
    void save(elements);
  });
  elements.form.querySelector("[data-cerrar]")?.addEventListener("click", () => elements.dialog.close());
}
