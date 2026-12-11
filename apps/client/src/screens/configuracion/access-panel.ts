import { ApiError } from "../../api/api-error";
import { changePassword, type SessionBody } from "../../api/auth";
import { setText } from "../../ui/dom";
import { bindForm } from "../../ui/form/bind-form";
import { showToast } from "../../ui/toast";

/** Muestra los bloques `[data-solo-dueno]` solo al dueño. Un dispositivo vinculado con código no tiene usuario. */
export function showOwnerBlocks(session: SessionBody | null): boolean {
  const owner = session?.user?.role === "owner";
  for (const block of document.querySelectorAll<HTMLElement>("[data-solo-dueno]")) {
    block.classList.toggle("hidden", !owner);
    block.classList.toggle("grid", owner);
  }
  return owner;
}

/** Sección «Acceso»: cuenta de la sesión, cambio de contraseña (solo el dueño) y cerrar sesión. */
export function mountAccessPanel(panel: HTMLElement, session: SessionBody | null): void {
  const account = session?.user
    ? `Entraste como ${session.user.email}.`
    : "Este dispositivo está vinculado con un código.";
  setText(panel, "[data-cuenta]", `${account} Dispositivo: ${session?.device.name ?? "—"}.`);
  const form = panel.querySelector<HTMLFormElement>("#clave-formulario");
  if (!form) return;
  bindForm(form, async (values) => {
    if (values.new !== values.confirm)
      throw new ApiError(400, "Las contraseñas no coinciden", { confirm: "No es igual a la contraseña nueva" });
    await changePassword({ current: values.current ?? "", new: values.new ?? "" });
    form.reset();
    showToast("Contraseña guardada. Los demás dispositivos tendrán que entrar otra vez.");
  });
}
