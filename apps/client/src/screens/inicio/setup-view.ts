import type { Dashboard } from "../../api/dashboard";
import { cloneTemplate, setText } from "../../ui/dom";
import type { DashboardElements } from "./elements";
import { type SetupStep, setupSteps, showsSetup } from "./setup-steps";

function stepItem(template: HTMLTemplateElement, step: SetupStep, index: number): HTMLLIElement {
  const item = cloneTemplate(template, HTMLLIElement);
  setText(item, "[data-numero]", step.done ? "" : String(index + 1));
  item.querySelector("[data-check]")?.classList.toggle("hidden", !step.done);
  item.querySelector("[data-marca]")?.classList.toggle("bg-success/15", step.done);
  setText(item, "[data-titulo]", step.title);
  setText(item, "[data-texto]", step.text);
  const action = item.querySelector<HTMLAnchorElement>("[data-accion]");
  if (action && !step.done) {
    action.href = step.href;
    action.textContent = step.action;
    action.classList.remove("hidden");
  }
  item.querySelector("[data-listo]")?.classList.toggle("hidden", !step.done);
  return item;
}

/** Pasos de la primera ejecución, hasta completarlos. */
export function renderSetup(elements: DashboardElements, data: Dashboard): void {
  const visible = showsSetup(data.setup);
  elements.setup.classList.toggle("hidden", !visible);
  if (!visible) return;
  const list = elements.setup.querySelector("[data-pasos]");
  list?.replaceChildren(...setupSteps(data.setup).map((step, index) => stepItem(elements.stepTemplate, step, index)));
}
