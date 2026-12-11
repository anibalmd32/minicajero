import { cloneTemplate, setText } from "../../ui/dom";
import { setMoney } from "../../ui/money-slot";
import { type CartLine, lineTotalUsd, maxQuantity } from "./cart";
import { type LineMarks, lineMessage } from "./line-marks";

const MESSAGE_TONES = { error: "text-error", warning: "text-amber-text" } as const;

function part<T extends Element>(item: HTMLElement, selector: string, type: abstract new () => T): T | null {
  const element = item.querySelector(selector);
  return element instanceof type ? element : null;
}

function renderMessage(item: HTMLElement, line: CartLine, marks: LineMarks): void {
  const message = lineMessage(marks, line);
  const slot = part(item, "[data-mensaje]", HTMLElement);
  if (!slot) return;
  slot.textContent = message?.text ?? "";
  slot.classList.toggle("hidden", message === null);
  slot.classList.toggle(MESSAGE_TONES.error, message?.tone === "error");
  slot.classList.toggle(MESSAGE_TONES.warning, message?.tone === "warning");
  item.classList.toggle("bg-error/5", message?.tone === "error");
}

function renderQuantity(item: HTMLElement, line: CartLine, marks: LineMarks): void {
  const input = part(item, "[data-cantidad]", HTMLInputElement);
  if (input && document.activeElement !== input) input.value = String(line.quantity);
  if (input) input.setAttribute("aria-invalid", String(marks.inputErrors.has(line.product_id)));
  const less = part(item, '[data-accion="menos"]', HTMLButtonElement);
  const more = part(item, '[data-accion="mas"]', HTMLButtonElement);
  if (less) less.disabled = line.quantity <= 1;
  if (more) more.disabled = line.quantity >= maxQuantity(line);
}

function label(item: HTMLElement, line: CartLine): void {
  part(item, "[data-cantidad]", HTMLInputElement)?.setAttribute("aria-label", `Cantidad de ${line.name}`);
  part(item, '[data-accion="menos"]', HTMLButtonElement)?.setAttribute("aria-label", `Una ${line.name} menos`);
  part(item, '[data-accion="mas"]', HTMLButtonElement)?.setAttribute("aria-label", `Una ${line.name} más`);
  part(item, '[data-accion="quitar"]', HTMLButtonElement)?.setAttribute("aria-label", `Quitar ${line.name}`);
}

/** Actualiza la línea en su sitio sin tocar la cantidad que el operador está escribiendo. */
export function updateCartLine(item: HTMLElement, line: CartLine, marks: LineMarks): void {
  setText(item, "[data-nombre]", line.name);
  setText(item, "[data-codigo]", line.code ? `${line.code} · ` : "");
  const unit = part(item, "[data-unitario]", HTMLElement);
  const total = part(item, "[data-importe]", HTMLElement);
  if (unit) setMoney(unit, line.price_usd_cents);
  if (total) setMoney(total, lineTotalUsd(line));
  label(item, line);
  renderQuantity(item, line, marks);
  renderMessage(item, line, marks);
}

/** Línea nueva del carrito desde su plantilla. */
export function createCartLine(template: HTMLTemplateElement, line: CartLine, marks: LineMarks): HTMLLIElement {
  const item = cloneTemplate(template, HTMLLIElement);
  item.dataset.id = line.product_id;
  updateCartLine(item, line, marks);
  return item;
}
