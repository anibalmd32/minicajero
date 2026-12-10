import { getSession, logout } from "../../api/auth";
import { isTauri } from "../../platform/runtime";
import { showToast } from "../../ui/toast";
import { formatLinkCode } from "../entrar/access-codes";
import { focusFirstEmpty, prepareAccessFields } from "../entrar/access-fields";
import { bindLinkForm } from "../entrar/access-forms";
import { capturedLinkCode } from "./capture-code";
import { currentBusinessNotice } from "./current-business";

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

/**
 * Si el dispositivo ya está en un negocio, lo dice antes de vincular: un enlace con el código de otro negocio lo
 * sacaría del suyo sin que se note. Al vincular, primero sale del negocio actual.
 */
function warnAboutCurrentBusiness(): () => Promise<void> {
  let current: string | null = null;
  const notice = document.querySelector<HTMLElement>("[data-negocio-actual]");
  void getSession()
    .then((session) => {
      current = session.business.name;
      if (!notice) return;
      notice.textContent = currentBusinessNotice(current);
      notice.classList.remove("hidden");
    })
    .catch(() => undefined);
  return async () => {
    if (current === null) return;
    await logout();
    current = null;
    notice?.classList.add("hidden");
  };
}

prepareAccessFields();
const codeInput = linkForm?.querySelector<HTMLInputElement>("[name=code]");
if (codeInput && code) codeInput.value = formatLinkCode(code);
if (linkForm) bindLinkForm(linkForm, warnAboutCurrentBusiness());
if (isMobileBrowser && code) showInstall(formatLinkCode(code));
else showForm();
