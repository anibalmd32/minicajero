import { ApiError } from "../../api/api-error";
import { adjustStock, type ProductBody } from "../../api/products";
import { setText } from "../../ui/dom";
import { bindForm } from "../../ui/form/bind-form";
import { clearFieldErrors } from "../../ui/form/field-errors";
import type { FormValues } from "../../ui/form/form-values";
import { openModal } from "../../ui/modal";
import { formatInteger, parseIntegerInput, unitsLabel } from "../../ui/number-input";
import { productLabel } from "../../ui/product-label";
import { showToast } from "../../ui/toast";
import {
  QUANTITY_LABELS,
  quantityError,
  resultingStock,
  stockMode,
  toAdjustment,
  withQuantityField,
} from "./stock-math";

/** Modal «Ajustar stock». `notifyStock` recibe el stock nuevo que llega de otro dispositivo. */
export type StockDialog = {
  open: (product: ProductBody) => void;
  notifyStock: (id: string, stock: number) => void;
  notifyDeleted: (id: string) => void;
};

type State = { product: ProductBody | null; saving: boolean };

function modeOf(form: HTMLFormElement): ReturnType<typeof stockMode> {
  return stockMode(form.querySelector<HTMLInputElement>('input[name="mode"]:checked')?.value);
}

function renderResult(form: HTMLFormElement, product: ProductBody | null): void {
  const result = form.querySelector<HTMLElement>("[data-resultado]");
  const quantityInput = form.elements.namedItem("quantity");
  if (!product || !result || !(quantityInput instanceof HTMLInputElement)) return;
  const mode = modeOf(form);
  setText(form, "[data-etiqueta-cantidad]", QUANTITY_LABELS[mode]);
  setText(form, "[data-stock-actual]", unitsLabel(product.stock));
  const quantity = parseIntegerInput(quantityInput.value);
  const error = quantity === null ? null : quantityError(mode, product.stock, quantity);
  result.classList.toggle("text-error", error !== null);
  if (quantity === null || error !== null) result.textContent = error ?? "";
  else result.textContent = `Queda en ${unitsLabel(resultingStock(mode, product.stock, quantity))}.`;
}

function changedNotice(stock: number): string {
  return `Otro dispositivo cambió el stock: ahora hay ${unitsLabel(stock)}. Revisa la cantidad.`;
}

function showNotice(form: HTMLFormElement, message: string | null): void {
  const notice = form.querySelector<HTMLElement>("[data-aviso-cambio]");
  if (!notice) return;
  notice.textContent = message ?? "";
  notice.classList.toggle("hidden", message === null);
}

async function send(form: HTMLFormElement, product: ProductBody, values: FormValues): Promise<ProductBody> {
  const mode = modeOf(form);
  const quantity = parseIntegerInput(values.quantity ?? "");
  const error = quantityError(mode, product.stock, quantity);
  if (error !== null || quantity === null) {
    throw new ApiError(400, "Revisa el ajuste de stock", { quantity: error ?? "Escribe la cantidad" });
  }
  try {
    return await adjustStock(product.id, toAdjustment(mode, quantity, values.reason ?? ""));
  } catch (caught) {
    throw withQuantityField(caught);
  }
}

function bindSave(dialog: HTMLDialogElement, form: HTMLFormElement, state: State, onSaved: (p: ProductBody) => void) {
  bindForm(form, async (values) => {
    const product = state.product;
    if (!product) return;
    state.saving = true;
    try {
      const saved = await send(form, product, values);
      dialog.close();
      showToast(`Stock de ${productLabel(saved)}: ${formatInteger(product.stock)} → ${unitsLabel(saved.stock)}`);
      onSaved(saved);
    } catch (error) {
      if (state.product && state.product.stock !== product.stock) showNotice(form, changedNotice(state.product.stock));
      throw error;
    } finally {
      state.saving = false;
    }
  });
}

/** Conecta el modal de ajuste: sumar, restar o fijar, con motivo opcional, como 1.x. */
export function bindStockDialog(
  dialog: HTMLDialogElement,
  form: HTMLFormElement,
  onSaved: (product: ProductBody) => void,
): StockDialog {
  const state: State = { product: null, saving: false };
  bindSave(dialog, form, state, onSaved);
  form.addEventListener("input", () => renderResult(form, state.product));
  form.addEventListener("change", (event) => {
    if (!(event.target instanceof HTMLInputElement) || event.target.name !== "mode") return;
    clearFieldErrors(form, "quantity");
    renderResult(form, state.product);
    form.querySelector<HTMLInputElement>('[name="quantity"]')?.focus();
  });
  dialog.addEventListener("close", () => (state.product = null));
  const open = (product: ProductBody) => {
    form.reset();
    showNotice(form, null);
    form.querySelector<HTMLButtonElement>("button[type=submit]")?.removeAttribute("disabled");
    state.product = product;
    setText(form, "[data-producto]", productLabel(product));
    renderResult(form, product);
    openModal(dialog);
    form.querySelector<HTMLInputElement>('[name="quantity"]')?.focus();
  };
  return { open, ...liveUpdates(form, state) };
}

function liveUpdates(form: HTMLFormElement, state: State) {
  const notifyStock = (id: string, stock: number) => {
    if (state.product?.id !== id || state.product.stock === stock) return;
    state.product = { ...state.product, stock };
    renderResult(form, state.product);
    if (!state.saving) showNotice(form, changedNotice(stock));
  };
  const notifyDeleted = (id: string) => {
    if (state.product?.id !== id) return;
    showNotice(form, "Otro dispositivo eliminó este producto. Ya no se puede ajustar.");
    form.querySelector<HTMLButtonElement>("button[type=submit]")?.setAttribute("disabled", "");
  };
  return { notifyStock, notifyDeleted };
}
