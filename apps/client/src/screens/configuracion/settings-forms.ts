import { errorMessage } from "../../api/api-error";
import { getSettings, type SettingsBody, updateSettings } from "../../api/settings";
import { onEvent, onResync } from "../../realtime/bus";
import { bindForm } from "../../ui/form/bind-form";
import { showToast } from "../../ui/toast";
import { type TrackedFields, trackFields } from "./field-tracking";
import {
  BUSINESS_FIELDS,
  fieldsToRefresh,
  SALES_FIELDS,
  type SettingsField,
  settingsChange,
  settingsFieldText,
} from "./settings-values";

type SettingsForm = { form: HTMLFormElement; fields: readonly SettingsField[]; tracked: TrackedFields; saved: string };

const KEPT_NOTICE =
  "Otro dispositivo cambió esta sección. Lo que estás escribiendo se mantiene; al guardar, quedan tus datos.";

function showBusinessName(name: string): void {
  const label = document.getElementById("negocio-actual");
  if (label) label.textContent = `Negocio: ${name}`;
}

function showNotice(form: HTMLFormElement, message: string | null): void {
  const notice = form.querySelector<HTMLElement>("[data-aviso-cambio]");
  if (!notice) return;
  notice.textContent = message ?? "";
  notice.classList.toggle("hidden", message === null);
}

function fill(target: SettingsForm, settings: SettingsBody, fields: readonly SettingsField[]): void {
  for (const field of fields)
    if (target.fields.includes(field)) target.tracked.show(field, settingsFieldText(settings, field));
}

function bindSave(target: SettingsForm, onSaved: (settings: SettingsBody) => void): void {
  bindForm(target.form, async (values) => {
    const settings = await updateSettings(settingsChange(values, target.fields));
    target.tracked.markSaved();
    showNotice(target.form, null);
    fill(target, settings, target.fields);
    showToast(target.saved);
    onSaved(settings);
  });
}

function applyRemote(target: SettingsForm, settings: SettingsBody, changed: readonly string[]): void {
  const mine = changed.filter((field) => (target.fields as readonly string[]).includes(field));
  const refresh = fieldsToRefresh(mine, target.tracked.editing());
  fill(target, settings, refresh);
  if (refresh.length < mine.length) showNotice(target.form, KEPT_NOTICE);
}

/** Secciones «Negocio» y «Ventas»: cargan, guardan cada una sus campos y siguen los cambios de otros dispositivos. */
export function mountSettingsForms(business: HTMLFormElement, sales: HTMLFormElement): void {
  const forms: SettingsForm[] = [
    { form: business, fields: BUSINESS_FIELDS, tracked: trackFields(business), saved: "Datos del negocio guardados" },
    { form: sales, fields: SALES_FIELDS, tracked: trackFields(sales), saved: "Ventas guardadas" },
  ];
  const load = async () => {
    const settings = await getSettings();
    for (const target of forms) applyRemote(target, settings, target.fields);
    showBusinessName(settings.business_name);
  };
  for (const target of forms) bindSave(target, (settings) => showBusinessName(settings.business_name));
  onEvent("settings.changed", ({ settings, changed }) => {
    for (const target of forms) applyRemote(target, settings, changed);
    showBusinessName(settings.business_name);
  });
  onResync(() => void load().catch(() => undefined));
  void load().catch((error) => showToast(`No se pudo leer la configuración. ${errorMessage(error)}`, "error"));
}
