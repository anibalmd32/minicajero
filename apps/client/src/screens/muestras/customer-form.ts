import { ApiError } from "../../api/api-error";
import { bindForm } from "../../ui/form/bind-form";
import type { FormValues } from "../../ui/form/form-values";
import { showToast } from "../../ui/toast";

const SIMULATED_SAVE_MS = 700;
const TAKEN_DOCUMENT = "12345678";

function validate(values: FormValues): void {
  const details: Record<string, string> = {};
  if ((values.nombre ?? "") === "") details.nombre = "Escribe el nombre del cliente";
  if (!/^\d{6,10}$/.test(values.documento ?? "")) details.documento = "El documento lleva de 6 a 10 números";
  if (Object.keys(details).length > 0) throw new ApiError(400, "Revisa los datos marcados", details);
}

async function simulateServer(values: FormValues): Promise<void> {
  await new Promise((resolve) => window.setTimeout(resolve, SIMULATED_SAVE_MS));
  if (values.documento === TAKEN_DOCUMENT) {
    throw new ApiError(409, "Ya existe un cliente con ese documento", {
      documento: `${values.tipo ?? "V"}-${TAKEN_DOCUMENT} ya está registrado`,
    });
  }
}

/** Formulario de cliente de muestra: valida, simula el servidor y muestra sus errores por campo. */
export function bindCustomerForm(dialog: HTMLDialogElement, form: HTMLFormElement): void {
  bindForm(form, async (values) => {
    validate(values);
    await simulateServer(values);
    dialog.close();
    form.reset();
    showToast("Cliente guardado");
  });
}
