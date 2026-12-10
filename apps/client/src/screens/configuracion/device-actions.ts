import { errorMessage } from "../../api/api-error";
import { type DeviceBody, renameDevice, revokeDevice } from "../../api/devices";
import { confirmAction } from "../../ui/confirm";
import { bindForm } from "../../ui/form/bind-form";
import { withBusyButton } from "../../ui/form/busy-button";
import { openModal } from "../../ui/modal";
import { showToast } from "../../ui/toast";

type Find = (id: string) => DeviceBody | undefined;

async function revoke(button: HTMLButtonElement, device: DeviceBody, reload: () => Promise<void>): Promise<void> {
  const confirmed = await confirmAction({
    title: `¿Desvincular «${device.name}»?`,
    message: "Sale de MiniCajero al momento y libera su cupo. Para volver a usarlo hay que vincularlo otra vez.",
    confirmText: "Desvincular",
    danger: true,
  });
  if (!confirmed) return;
  try {
    await withBusyButton(button, () => revokeDevice(device.id));
    showToast(`«${device.name}» desvinculado`);
    await reload();
  } catch (error) {
    showToast(errorMessage(error), "error");
  }
}

function openRename(dialog: HTMLDialogElement, form: HTMLFormElement, device: DeviceBody, opener: Element): void {
  form.reset();
  form.dataset.id = device.id;
  const input = form.querySelector<HTMLInputElement>("[name=name]");
  if (input) input.value = device.name;
  openModal(dialog, opener);
  input?.select();
}

/** Conecta «Renombrar» y «Desvincular» de la tabla y el formulario de renombrar. */
export function bindDeviceActions(
  body: HTMLElement,
  dialog: HTMLDialogElement,
  form: HTMLFormElement,
  find: Find,
  reload: () => Promise<void>,
): void {
  body.addEventListener("click", (event) => {
    const button = event.target instanceof Element ? event.target.closest<HTMLButtonElement>("[data-accion]") : null;
    const device = find(button?.dataset.id ?? "");
    if (!button || !device) return;
    if (button.dataset.accion === "renombrar") openRename(dialog, form, device, button);
    else void revoke(button, device, reload);
  });
  bindForm(form, async (values) => {
    await renameDevice(form.dataset.id ?? "", values.name ?? "");
    dialog.close();
    showToast("Nombre guardado");
    await reload();
  });
}
