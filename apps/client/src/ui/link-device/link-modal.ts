import { errorMessage } from "../../api/api-error";
import { createLinkCode, type DeviceLinkedPayload, type LinkCodeBody, listDevices } from "../../api/devices";
import { type EventMeta, onEvent } from "../../realtime/bus";
import { capacityLabel, isAtCapacity } from "../../screens/configuracion/device-format";
import { currentSession } from "../current-session";
import { openModal } from "../modal";
import { showToast } from "../toast";
import { formatCountdown, issuedAt, localExpiry, remainingSeconds, shouldRenew, wasLinkedWithCode } from "./countdown";
import { LinkModalView } from "./link-modal-view";

const TICK_MS = 1000;

class LinkModal {
  private timer: number | undefined;
  private renewing = false;
  private session = 0;
  private firstCodeIssuedAt: number | null = null;

  constructor(private readonly view: LinkModalView) {
    view.dialog.addEventListener("close", () => this.stop());
    view.dialog.querySelector("[data-vinculo-reintentar]")?.addEventListener("click", () => void this.start());
    onEvent("device.linked", (device, meta) => this.onLinked(device, meta));
  }

  open(opener: Element | null): void {
    openModal(this.view.dialog, opener);
    void this.start();
  }

  private async start(): Promise<void> {
    const run = ++this.session;
    this.view.show("cargando");
    try {
      const [devices, session] = await Promise.all([listDevices(), currentSession()]);
      const max = session?.business.max_devices ?? Number.POSITIVE_INFINITY;
      if (run !== this.session) return;
      if (isAtCapacity(devices.length, max)) this.view.showMessage("lleno", fullMessage(devices.length, max));
      else await this.renew(run);
    } catch (error) {
      if (run === this.session) this.view.showMessage("error", errorMessage(error));
    }
  }

  private async renew(run: number): Promise<void> {
    this.renewing = true;
    try {
      const code = await createLinkCode();
      if (run === this.session && this.view.dialog.open) this.showCode(code, run);
    } finally {
      this.renewing = false;
    }
  }

  private showCode(code: LinkCodeBody, run: number): void {
    this.view.showCode(code.code, code.url);
    this.firstCodeIssuedAt ??= issuedAt(code.expires_at);
    window.clearInterval(this.timer);
    const expiresAt = localExpiry(Date.now());
    let renewed = false;
    const tick = () => {
      const seconds = remainingSeconds(expiresAt, Date.now());
      this.view.showCountdown(`Vence en ${formatCountdown(seconds)}. Se renueva solo.`);
      if (!shouldRenew(seconds) || renewed || this.renewing) return;
      renewed = true;
      void this.renew(run).catch((error) => this.fail(error, run));
    };
    tick();
    this.timer = window.setInterval(tick, TICK_MS);
  }

  private fail(error: unknown, run: number): void {
    if (run !== this.session) return;
    window.clearInterval(this.timer);
    this.view.showMessage("error", errorMessage(error));
  }

  private onLinked(device: DeviceLinkedPayload, meta: EventMeta): void {
    if (!this.view.dialog.open) return;
    if (!wasLinkedWithCode(device.origin, meta.createdAt, this.firstCodeIssuedAt)) return;
    this.view.dialog.close();
    showToast(`«${device.name}» se vinculó`);
  }

  private stop(): void {
    this.session += 1;
    this.firstCodeIssuedAt = null;
    window.clearInterval(this.timer);
  }
}

function fullMessage(used: number, max: number): string {
  return `Ya usas ${capacityLabel(used, max)} dispositivos. Desvincula uno en Configuración para vincular otro.`;
}

/** Conecta los botones `data-abre-vinculo` con el modal de vínculo. */
export function bindLinkModal(): void {
  const dialog = document.getElementById("vincular-dispositivo");
  if (!(dialog instanceof HTMLDialogElement)) return;
  const modal = new LinkModal(new LinkModalView(dialog));
  for (const opener of document.querySelectorAll<HTMLElement>("[data-abre-vinculo]")) {
    opener.addEventListener("click", () => {
      const menu = opener.closest("dialog");
      menu?.close();
      modal.open(menu ? document.activeElement : opener);
    });
  }
}
