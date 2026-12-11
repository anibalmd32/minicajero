import { liveState, onLiveState } from "../../realtime/live-status";
import { describeLiveState } from "../../ui/live-view";

const DOT_CLASS = {
  success: "status-success",
  warning: "status-warning",
  error: "status-error",
  neutral: "bg-base-300",
};

/** Indicador «En vivo» o «Reconectando» de la pantalla. */
export function mountLiveChip(chip: HTMLElement): void {
  const render = () => {
    const view = describeLiveState(liveState());
    const dot = chip.querySelector<HTMLElement>("[data-punto]");
    if (dot) dot.className = `status status-lg ${DOT_CLASS[view.tone]}`;
    const text = chip.querySelector<HTMLElement>("[data-texto]");
    if (text) text.textContent = view.label;
    chip.title = view.detail;
  };
  render();
  onLiveState(render);
}
