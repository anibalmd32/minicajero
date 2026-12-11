import { ApiError, errorMessage } from "../../api/api-error";
import { businessIsEmpty, exportBusinessData, type ImportSummary, importLegacyBackup } from "../../api/business-data";
import { platform } from "../../platform/runtime";
import { onEvent, onResync } from "../../realtime/bus";
import { confirmAction } from "../../ui/confirm";
import { requiredElement, setText } from "../../ui/dom";
import { bindForm } from "../../ui/form/bind-form";
import { withBusyButton } from "../../ui/form/busy-button";
import { showToast } from "../../ui/toast";
import { importProgressText, importSummaryLines } from "./import-view";

function saveFile(blob: Blob, filename: string): void {
  const url = URL.createObjectURL(blob);
  const link = document.createElement("a");
  link.href = url;
  link.download = filename;
  document.body.append(link);
  link.click();
  link.remove();
  window.setTimeout(() => URL.revokeObjectURL(url), 60_000);
}

function bindExport(panel: HTMLElement): void {
  const button = requiredElement(panel, "#datos-descargar", HTMLButtonElement);
  if (platform() === "android") {
    panel.querySelector("[data-descarga-android]")?.classList.remove("hidden");
    button.disabled = true;
    return;
  }
  button.addEventListener("click", async () => {
    try {
      const file = await withBusyButton(button, exportBusinessData);
      saveFile(file.blob, file.filename);
      showToast("Datos descargados");
    } catch (error) {
      showToast(`No se pudieron descargar los datos. ${errorMessage(error)}`, "error");
    }
  });
}

function showProgress(panel: HTMLElement, fraction: number | null): void {
  const box = panel.querySelector<HTMLElement>("[data-importar-avance]");
  const bar = panel.querySelector<HTMLProgressElement>("[data-barra]");
  box?.classList.toggle("hidden", fraction === null);
  if (!bar || fraction === null) return;
  if (fraction >= 1) bar.removeAttribute("value");
  else bar.value = Math.round(fraction * 100);
  setText(panel, "[data-avance-texto]", importProgressText(fraction));
}

function showSummary(panel: HTMLElement, summary: ImportSummary): void {
  const list = panel.querySelector<HTMLElement>("[data-resumen-lista]");
  list?.replaceChildren(
    ...importSummaryLines(summary).map((line) => Object.assign(document.createElement("li"), { textContent: line })),
  );
  panel.querySelector("[data-importar-resumen]")?.classList.remove("hidden");
}

function warnBeforeLeaving(event: BeforeUnloadEvent): void {
  event.preventDefault();
}

async function importFile(panel: HTMLElement, file: File): Promise<void> {
  const confirmed = await confirmAction({
    title: "¿Importar los datos de MiniCajero 1.x?",
    message: `Se traen los clientes, productos, facturas, abonos y movimientos de «${file.name}» a este negocio. No se puede deshacer.`,
    confirmText: "Importar",
  });
  if (!confirmed) return;
  panel.querySelector("[data-importar-resumen]")?.classList.add("hidden");
  showProgress(panel, 0);
  window.addEventListener("beforeunload", warnBeforeLeaving);
  try {
    showSummary(panel, await importLegacyBackup(file, (fraction) => showProgress(panel, fraction)));
    showToast("Importación terminada");
  } finally {
    window.removeEventListener("beforeunload", warnBeforeLeaving);
    showProgress(panel, null);
  }
}

async function checkEmpty(panel: HTMLElement, form: HTMLFormElement): Promise<void> {
  const empty = await businessIsEmpty().catch(() => true);
  panel.querySelector("[data-importar-ocupado]")?.classList.toggle("hidden", empty);
  for (const control of form.querySelectorAll<HTMLInputElement | HTMLButtonElement>("input, button"))
    control.disabled = !empty;
}

function bindImport(panel: HTMLElement): void {
  const form = requiredElement(panel, "#importar-formulario", HTMLFormElement);
  const input = requiredElement(form, "#importar-archivo", HTMLInputElement);
  const recheck = () => void checkEmpty(panel, form);
  bindForm(form, async () => {
    const file = input.files?.[0];
    if (!file) throw new ApiError(400, "Elige el archivo", { file: "Elige el archivo de respaldo de MiniCajero 1.x" });
    await importFile(panel, file);
    recheck();
  });
  onEvent("data.imported", (summary) => {
    form.reset();
    showSummary(panel, summary);
    recheck();
  });
  onResync(recheck);
  recheck();
}

/** Sección «Datos»: descargar los datos (cualquier dispositivo) e importar desde 1.x (solo el dueño). */
export function mountDataPanel(panel: HTMLElement, owner: boolean): void {
  bindExport(panel);
  if (owner) bindImport(panel);
}
