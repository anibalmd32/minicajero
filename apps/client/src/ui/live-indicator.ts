import { liveState, onLiveState } from "../realtime/live-status";
import { describeLiveState } from "./live-view";
import { showToast } from "./toast";

const DOT_CLASS = {
  success: "status-success",
  warning: "status-warning",
  error: "status-error",
  neutral: "bg-base-300",
};

/** Muestra el estado en vivo en la barra y avisa una vez cuando hay demasiadas ventanas abiertas. */
export function mountLiveIndicator(): void {
  const root = document.querySelector<HTMLElement>("[data-vivo]");
  const dot = root?.querySelector<HTMLElement>("[data-vivo-punto]");
  const text = root?.querySelector<HTMLElement>("[data-vivo-texto]");
  if (!root || !dot || !text) return;
  const render = () => {
    const state = liveState();
    const view = describeLiveState(state);
    root.classList.toggle("hidden", state === "live");
    root.classList.toggle("md:flex", state === "live");
    root.classList.toggle("flex", state !== "live");
    dot.className = `status ${DOT_CLASS[view.tone]}`;
    text.textContent = view.label;
    root.title = view.detail;
  };
  render();
  onLiveState((state) => {
    render();
    if (state === "too-many") showToast(describeLiveState(state).detail, "warning");
  });
}
