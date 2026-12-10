import { type DeviceBody, listDevices } from "../../api/devices";
import { onEvent, onResync } from "../../realtime/bus";
import { currentSession } from "../../ui/current-session";
import { createList } from "../../ui/list";
import { bindDeviceActions } from "./device-actions";
import { capacityLabel, isAtCapacity } from "./device-format";
import { deviceRow } from "./device-row";

const root = document.getElementById("lista-dispositivos");
const body = root?.querySelector<HTMLElement>("[data-filas]");
const template = document.getElementById("fila-dispositivo");
const dialog = document.getElementById("renombrar-dispositivo");
const form = document.getElementById("renombrar-formulario");
let devices: DeviceBody[] = [];

function renderCapacity(used: number, max: number | undefined): void {
  const label = document.querySelector("[data-cupo]");
  if (label)
    label.textContent = max === undefined ? `${used} dispositivos` : `${capacityLabel(used, max)} dispositivos`;
  document
    .querySelector("[data-cupo-lleno]")
    ?.classList.toggle("hidden", max === undefined || !isAtCapacity(used, max));
}

async function loadDevices() {
  const [items, session] = await Promise.all([listDevices(), currentSession()]);
  devices = items;
  renderCapacity(items.length, session?.business.max_devices);
  return { items, total: items.length, limit: Math.max(items.length, 1), offset: 0 };
}

if (
  root &&
  body &&
  template instanceof HTMLTemplateElement &&
  dialog instanceof HTMLDialogElement &&
  form instanceof HTMLFormElement
) {
  const list = createList<DeviceBody>({
    root,
    noun: { one: "dispositivo", other: "dispositivos" },
    load: loadDevices,
    render: (items) => body.replaceChildren(...items.map((device) => deviceRow(template, device, new Date()))),
  });
  bindDeviceActions(body, dialog, form, (id) => devices.find((device) => device.id === id), list.reload);
  onEvent("device.linked", () => void list.reload());
  onEvent("device.revoked", () => void list.reload());
  onResync(() => void list.reload());
  void list.goTo(0);
}
