import { getSession } from "../../api/auth";
import { loginDestination } from "../../api/login-url";
import { platform } from "../../platform/runtime";
import { focusFirstEmpty, prepareAccessFields } from "./access-fields";
import { bindActivateForm, bindLinkForm, bindLoginForm } from "./access-forms";
import { initialMode, reasonMessage } from "./access-mode";

function form(mode: string): HTMLFormElement | null {
  return document.querySelector<HTMLFormElement>(`form[data-acceso="${mode}"]`);
}

function showReason(): void {
  const message = reasonMessage(window.location.search);
  const slot = document.querySelector<HTMLElement>("[data-motivo]");
  if (!message || !slot) return;
  slot.textContent = message;
  slot.classList.remove("hidden");
}

function selectMode(mode: string): void {
  const radio = document.querySelector<HTMLInputElement>(`input[name=modo][value="${mode}"]`);
  if (radio) radio.checked = true;
  const target = form(mode);
  if (target) focusFirstEmpty(target);
}

const loginForm = form("entrar");
const linkForm = form("codigo");
const activateForm = form("activar");
showReason();
prepareAccessFields();
if (loginForm) bindLoginForm(loginForm);
if (linkForm) bindLinkForm(linkForm);
if (activateForm) bindActivateForm(activateForm);
selectMode(initialMode(platform(), window.location.search));
void getSession()
  .then(() => window.location.replace(loginDestination(window.location.search)))
  .catch(() => undefined);
