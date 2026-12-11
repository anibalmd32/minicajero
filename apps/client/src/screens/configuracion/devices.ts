import { type DeviceBody, listDevices } from "../../api/devices";
import { onEvent, onResync } from "../../realtime/bus";
import { currentSession } from "../../ui/current-session";
import { requiredElement } from "../../ui/dom";
import { createList } from "../../ui/list";
import { bindDeviceActions } from "./device-actions";
import { capacityLabel, isAtCapacity } from "./device-format";
import { deviceRow } from "./device-row";

function renderCapacity(used: number, max: number | undefined): void {
  const label = document.querySelector("[data-cupo]");
  if (label)
    label.textContent = max === undefined ? `${used} dispositivos` : `${capacityLabel(used, max)} dispositivos`;
  document
    .querySelector("[data-cupo-lleno]")
    ?.classList.toggle("hidden", max === undefined || !isAtCapacity(used, max));
}

/** Sección «Dispositivos»: lista con cupo, renombrar y desvincular, al día con los vínculos. */
export function mountDevices(root: ParentNode = document): void {
  const list = requiredElement(root, "#lista-dispositivos", HTMLElement);
  const body = requiredElement(list, "[data-filas]", HTMLElement);
  const template = requiredElement(root, "#fila-dispositivo", HTMLTemplateElement);
  let devices: DeviceBody[] = [];
  const load = async () => {
    const [items, session] = await Promise.all([listDevices(), currentSession()]);
    devices = items;
    renderCapacity(items.length, session?.business.max_devices);
    return { items, total: items.length, limit: Math.max(items.length, 1), offset: 0 };
  };
  const render = (items: DeviceBody[]) => body.replaceChildren(...items.map((d) => deviceRow(template, d, new Date())));
  const controller = createList<DeviceBody>({
    root: list,
    noun: { one: "dispositivo", other: "dispositivos" },
    load,
    render,
  });
  const dialog = requiredElement(root, "#renombrar-dispositivo", HTMLDialogElement);
  const form = requiredElement(root, "#renombrar-formulario", HTMLFormElement);
  bindDeviceActions(body, dialog, form, (id) => devices.find((device) => device.id === id), controller.reload);
  onEvent("device.linked", () => void controller.reload());
  onEvent("device.revoked", () => void controller.reload());
  onResync(() => void controller.reload());
  void controller.goTo(0);
}
