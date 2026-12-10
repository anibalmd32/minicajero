import { isTauri } from "../../platform/runtime";
import { showToast } from "../../ui/toast";
import { formatLinkCode } from "../entrar/access-codes";
import { focusFirstEmpty, prepareAccessFields } from "../entrar/access-fields";
import { bindLinkForm } from "../entrar/access-forms";
import { capturedLinkCode } from "./capture-code";

const code = capturedLinkCode();
const linkForm = document.querySelector<HTMLFormElement>('form[data-acceso="codigo"]');
const install = document.querySelector<HTMLElement>("[data-instalar]");
const formPanel = document.querySelector<HTMLElement>("[data-formulario]");
const isMobileBrowser = !isTauri() && /android/i.test(navigator.userAgent);

function showForm(): void {
  install?.classList.add("hidden");
  formPanel?.classList.remove("hidden");
  if (linkForm) focusFirstEmpty(linkForm);
}

function showInstall(formatted: string): void {
  const big = install?.querySelector<HTMLElement>("[data-codigo-grande]");
  if (big) big.textContent = formatted;
  install?.classList.remove("hidden");
  formPanel?.classList.add("hidden");
  install?.querySelector("[data-copiar]")?.addEventListener("click", async () => {
    const copied = await navigator.clipboard.writeText(formatted).then(
      () => true,
      () => false,
    );
    showToast(copied ? "Código copiado" : "No se pudo copiar. Escríbelo a mano.", copied ? "success" : "error");
  });
  install?.querySelector("[data-usar-navegador]")?.addEventListener("click", showForm);
}

prepareAccessFields();
const codeInput = linkForm?.querySelector<HTMLInputElement>("[name=code]");
if (codeInput && code) codeInput.value = formatLinkCode(code);
if (linkForm) bindLinkForm(linkForm);
if (isMobileBrowser && code) showInstall(formatLinkCode(code));
else showForm();
