import { platform } from "../../platform/runtime";
import { scanQrCode } from "../../platform/scanner";
import { showToast } from "../../ui/toast";
import { formatActivationKey, formatLinkCode } from "./access-codes";
import { suggestDeviceName } from "./device-name";

function formatWhileTyping(input: HTMLInputElement, format: (raw: string) => string): void {
  input.addEventListener("input", () => {
    const formatted = format(input.value);
    if (formatted !== input.value) input.value = formatted;
  });
}

function bindScanButton(root: ParentNode): void {
  for (const button of root.querySelectorAll<HTMLButtonElement>("[data-escanear]")) {
    button.classList.toggle("hidden", platform() !== "android");
    button.addEventListener("click", async () => {
      const code = await scanQrCode().catch(() => null);
      const input = button.form?.querySelector<HTMLInputElement>("[name=code]");
      if (code && input) input.value = formatLinkCode(code);
      else showToast("Aún no se puede escanear aquí. Escribe el código.", "info");
    });
  }
}

/** Prepara los campos: nombre del dispositivo propuesto, formato de clave y código, y botón de escanear. */
export function prepareAccessFields(root: ParentNode = document): void {
  const deviceName = suggestDeviceName(platform(), navigator.userAgent);
  for (const input of root.querySelectorAll<HTMLInputElement>("input[name=device_name]")) {
    if (input.value === "") input.value = deviceName;
  }
  for (const input of root.querySelectorAll<HTMLInputElement>("input[name=key]"))
    formatWhileTyping(input, formatActivationKey);
  for (const input of root.querySelectorAll<HTMLInputElement>("input[name=code]"))
    formatWhileTyping(input, formatLinkCode);
  bindScanButton(root);
}

/** Enfoca el primer campo vacío del formulario. */
export function focusFirstEmpty(form: HTMLFormElement): void {
  const fields = [...form.querySelectorAll<HTMLInputElement>("input:not([type=hidden])")];
  (fields.find((field) => field.value === "") ?? fields[0])?.focus();
}
