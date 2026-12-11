import { ApiError } from "../../api/api-error";
import type { ProductBody, ProductInput } from "../../api/products";
import type { FormValues } from "../../ui/form/form-values";
import { currentRate } from "../../ui/money-preferences";
import {
  formatCentsInput,
  numberForRequest,
  parseDecimalInput,
  parseIntegerInput,
  unitsLabel,
} from "../../ui/number-input";
import { pricePreview, priceProblem } from "./price-preview";

function field(form: HTMLFormElement, name: string): HTMLInputElement | null {
  const element = form.elements.namedItem(name);
  return element instanceof HTMLInputElement ? element : null;
}

/** Pone el valor de un campo del formulario. */
export function setFieldValue(form: HTMLFormElement, name: string, value: string): void {
  const input = field(form, name);
  if (input) input.value = value;
}

/** Rellena el formulario con un producto existente. */
export function fillProduct(form: HTMLFormElement, product: ProductBody): void {
  setFieldValue(form, "name", product.name);
  setFieldValue(form, "code", product.code ?? "");
  setFieldValue(form, "price_usd", formatCentsInput(product.price_usd_cents));
  const active = field(form, "active");
  if (active) active.checked = product.active;
  showCurrentStock(form, product.stock);
}

/** Muestra el stock actual en modo edición. */
export function showCurrentStock(form: HTMLFormElement, stock: number): void {
  const current = form.querySelector<HTMLElement>("[data-stock-actual]");
  if (current) current.textContent = unitsLabel(stock);
}

/** Alterna los bloques del alta (stock inicial) y de la edición (stock actual). */
export function showMode(form: HTMLFormElement, editing: boolean): void {
  form.querySelector("[data-solo-alta]")?.classList.toggle("hidden", editing);
  form.querySelector("[data-solo-edicion]")?.classList.toggle("hidden", !editing);
}

/** Pinta el equivalente del precio en bolívares, o su problema. */
export function renderPricePreview(form: HTMLFormElement): void {
  const preview = form.querySelector<HTMLElement>("[data-precio-vista]");
  if (!preview) return;
  const result = pricePreview(field(form, "price_usd")?.value ?? "", currentRate());
  preview.textContent = result.text;
  preview.classList.toggle("text-error", result.problem);
  preview.classList.toggle("text-ink-soft", !result.problem);
}

/** Datos para la API. Los precios ambiguos se frenan aquí con su pista; el resto lo valida el servidor. */
export function toProductInput(values: FormValues, editing: boolean): ProductInput {
  const priceText = values.price_usd ?? "";
  const problem = priceProblem(priceText);
  if (problem !== null) throw new ApiError(400, "Revisa el precio", { price_usd: problem });
  const input: ProductInput = {
    code: (values.code ?? "").toUpperCase(),
    name: values.name ?? "",
    price_usd: numberForRequest(parseDecimalInput(priceText), priceText),
    active: values.active === "1",
  };
  if (!editing) {
    const stockText = values.stock ?? "";
    input.stock = stockText === "" ? 0 : numberForRequest(parseIntegerInput(stockText), stockText);
  }
  return input;
}
