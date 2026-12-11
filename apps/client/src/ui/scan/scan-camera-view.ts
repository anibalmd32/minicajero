import { CAMERA_PROBLEM_TEXTS, type CameraProblem, canRetryCamera } from "./camera-problems";
import type { ScanSheetElements } from "./scan-sheet-elements";

/** Estado de la cámara en la vista. */
export type CameraView =
  | { kind: "starting" }
  | { kind: "running"; torch: boolean | null }
  | { kind: "problem"; problem: CameraProblem };

function showNotice(elements: ScanSheetElements, view: Exclude<CameraView, { kind: "running" }>): void {
  const starting = view.kind === "starting";
  elements.spinner.classList.toggle("hidden", !starting);
  elements.message.textContent = starting ? "Abriendo la cámara…" : CAMERA_PROBLEM_TEXTS[view.problem];
  elements.retry.classList.toggle("hidden", starting || !canRetryCamera(view.problem));
}

/** Muestra la cámara en marcha, abriéndose o con su problema y, si se puede, «Reintentar». */
export function renderCameraView(elements: ScanSheetElements, view: CameraView): void {
  const running = view.kind === "running";
  elements.guide.classList.toggle("hidden", !running);
  elements.notice.classList.toggle("hidden", running);
  elements.notice.classList.toggle("flex", !running);
  elements.torch.classList.toggle("hidden", !running || view.torch === null);
  if (running) elements.torch.setAttribute("aria-pressed", String(view.torch === true));
  else showNotice(elements, view);
}
