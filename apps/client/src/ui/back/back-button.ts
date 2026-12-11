import { exitApp, onAndroidBack } from "../../platform/back-button";
import { confirmAction } from "../confirm";
import { isModalBusy, topOpenDialog } from "../modal";
import { type BackAction, type BackState, backPlace, decideBack } from "./back-decision";

function currentState(canGoBack: boolean): BackState {
  const dialog = topOpenDialog();
  return {
    topModal: dialog ? (isModalBusy(dialog) ? "busy" : "open") : null,
    place: backPlace(window.location.pathname),
    canGoBack,
  };
}

async function confirmExit(): Promise<void> {
  const leave = await confirmAction({
    title: "¿Salir de MiniCajero?",
    message: "Lo que tengas en la venta queda guardado.",
    confirmText: "Salir",
  });
  if (leave) await exitApp();
}

function perform(action: BackAction): void {
  if (action === "close-modal") topOpenDialog()?.close();
  else if (action === "confirm-exit") void confirmExit();
  else if (action === "exit") void exitApp();
  else if (action === "go-back") window.history.back();
  else if (action === "go-home") window.location.assign("/");
}

/** Conecta el botón atrás de Android: cierra el modal de arriba, vuelve atrás y en Inicio pide confirmar la salida. */
export function bindBackButton(): void {
  void onAndroidBack((canGoBack) => perform(decideBack(currentState(canGoBack || window.history.length > 1))));
}
