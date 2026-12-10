import type { DeviceBody } from "../../api/devices";
import { lastSeenLabel, platformLabel } from "./device-format";

function setText(row: ParentNode, selector: string, text: string): void {
  const element = row.querySelector(selector);
  if (element) element.textContent = text;
}

/** Fila de la lista de dispositivos a partir de la plantilla `#fila-dispositivo`. */
export function deviceRow(template: HTMLTemplateElement, device: DeviceBody, now: Date): DocumentFragment {
  const row = template.content.cloneNode(true) as DocumentFragment;
  const platform = platformLabel(device.platform);
  const lastSeen = lastSeenLabel(device.last_seen_at, now);
  setText(row, "[data-nombre]", device.name);
  setText(row, "[data-plataforma]", platform);
  setText(row, "[data-uso]", lastSeen);
  setText(row, "[data-meta]", `${platform} · ${lastSeen}`);
  row.querySelector("[data-actual]")?.classList.toggle("hidden", !device.current);
  if (device.current) row.querySelector('[data-accion="desvincular"]')?.remove();
  for (const button of row.querySelectorAll<HTMLElement>("[data-accion]")) {
    button.dataset.id = device.id;
    button.setAttribute("aria-label", `${button.textContent?.trim() ?? ""} «${device.name}»`);
  }
  return row;
}
