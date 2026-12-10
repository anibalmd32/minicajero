import { ApiError } from "../../api/api-error";
import { activate, link, login, type SessionBody } from "../../api/auth";
import { loginDestination } from "../../api/login-url";
import { bindForm, leavingPage } from "../../ui/form/bind-form";
import type { FormValues } from "../../ui/form/form-values";
import { rememberWelcome } from "../../ui/welcome";
import { accessErrorMessage } from "./device-limit";

type Submit = (values: FormValues) => Promise<SessionBody>;

const value = (values: FormValues, name: string) => values[name] ?? "";

function bindAccessForm(form: HTMLFormElement, submit: Submit): void {
  bindForm(form, async (values) => {
    try {
      rememberWelcome((await submit(values)).business.name);
    } catch (error) {
      if (!(error instanceof ApiError)) throw error;
      throw new ApiError(error.status, accessErrorMessage(error), error.details);
    }
    window.location.replace(loginDestination(window.location.search));
    return leavingPage();
  });
}

/** Formulario «Entrar» con correo y contraseña. */
export function bindLoginForm(form: HTMLFormElement): void {
  bindAccessForm(form, (values) =>
    login({
      email: value(values, "email"),
      password: value(values, "password"),
      device_name: value(values, "device_name"),
    }),
  );
}

/**
 * Formulario «Tengo un código». `beforeLink` corre antes de vincular: `/vincular` lo usa para salir del negocio en
 * el que el dispositivo ya estaba.
 */
export function bindLinkForm(form: HTMLFormElement, beforeLink: () => Promise<void> = async () => undefined): void {
  bindAccessForm(form, async (values) => {
    await beforeLink();
    return link({ code: value(values, "code"), device_name: value(values, "device_name") });
  });
}

/** Formulario «Activar mi cuenta». */
export function bindActivateForm(form: HTMLFormElement): void {
  bindAccessForm(form, (values) =>
    activate({
      key: value(values, "key"),
      business_name: value(values, "business_name"),
      email: value(values, "email"),
      password: value(values, "password"),
      device_name: value(values, "device_name"),
    }),
  );
}
