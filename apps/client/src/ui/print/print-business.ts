import type { SettingsBody } from "../../api/settings";
import { setText } from "../dom";

const FALLBACK_NAME = "MiniCajero";

function optionalLine(root: ParentNode, selector: string, text: string): void {
  const element = root.querySelector<HTMLElement>(selector);
  if (!element) return;
  element.textContent = text;
  element.classList.toggle("hidden", text === "");
}

/** Indica si faltan datos del negocio para el encabezado. */
export function isBusinessIncomplete(settings: SettingsBody | null): boolean {
  if (settings === null) return false;
  const values = [settings.business_name, settings.business_rif, settings.business_address, settings.business_phone];
  return values.some((value) => value.trim() === "");
}

/** Pinta los datos del negocio en el encabezado de la hoja y el aviso si falta alguno. */
export function renderBusinessHeader(root: ParentNode, settings: SettingsBody | null): void {
  setText(root, "[data-negocio-nombre]", settings?.business_name.trim() || FALLBACK_NAME);
  const rif = settings?.business_rif.trim() ?? "";
  const phone = settings?.business_phone.trim() ?? "";
  optionalLine(root, "[data-negocio-rif]", rif ? `RIF: ${rif}` : "");
  optionalLine(root, "[data-negocio-direccion]", settings?.business_address.trim() ?? "");
  optionalLine(root, "[data-negocio-telefono]", phone ? `Teléfono: ${phone}` : "");
  document.querySelector("[data-aviso-negocio]")?.classList.toggle("hidden", !isBusinessIncomplete(settings));
}
