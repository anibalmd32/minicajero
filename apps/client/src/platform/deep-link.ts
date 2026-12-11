import { getCurrent, onOpenUrl } from "@tauri-apps/plugin-deep-link";
import { platform } from "./runtime";

/** Avisa de cada enlace con el que se abre la app de Android: el del arranque y los que llegan con ella abierta. */
export async function onAppLinkOpened(handler: (url: string) => void): Promise<void> {
  if (platform() !== "android") return;
  const current = await getCurrent().catch(() => null);
  for (const url of current ?? []) handler(url);
  await onOpenUrl((urls) => {
    for (const url of urls) handler(url);
  });
}
