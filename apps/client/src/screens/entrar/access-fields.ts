import { platform } from "../../platform/runtime";
import { scanQrCode } from "../../platform/scanner";
import { showToast } from "../../ui/toast";
import { caretAfterFormat, formatActivationKey, formatLinkCode, linkCodeFromScan } from "./access-codes";
import { suggestDeviceName } from "./device-name";

function applyFormat(input: HTMLInputElement, format: (raw: string) => string): void {
  const formatted = format(input.value);
  if (formatted === input.value) return;
  const caret = caretAfterFormat(input.value, input.selectionStart ?? input.value.length, format);
  input.value = formatted;
  input.setSelectionRange(caret, caret);
}

function formatWhileTyping(input: HTMLInputElement, format: (raw: string) => string): void {
  input.addEventListener("input", (event) => {
    if (!(event instanceof InputEvent && event.isComposing)) applyFormat(input, format);
  });
  input.addEventListener("compositionend", () => applyFormat(input, format));
}

function bindScanButton(root: ParentNode): void {
  for (const button of root.querySelectorAll<HTMLButtonElement>("[data-escanear]")) {
    button.classList.toggle("hidden", platform() !== "android");
    button.addEventListener("click", async () => {
      const code = await scanQrCode().catch(() => null);
      const input = button.form?.querySelector<HTMLInputElement>("[name=code]");
      if (code && input) input.value = linkCodeFromScan(code);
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
