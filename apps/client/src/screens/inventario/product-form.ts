import type { EntityChangedPayload, ProductBody } from "../../api/products";
import { createProduct, getProductByCode, updateProduct } from "../../api/products";
import { flash } from "../../ui/flash";
import { bindForm } from "../../ui/form/bind-form";
import { clearFieldErrors, showFieldErrors } from "../../ui/form/field-errors";
import { openModal } from "../../ui/modal";
import { MONEY_CHANGE_EVENT } from "../../ui/money-preferences";
import { productLabel } from "../../ui/product-label";
import { showToast } from "../../ui/toast";
import type { InventoryElements } from "./elements";
import {
  fillProduct,
  renderPricePreview,
  setFieldValue,
  showCurrentStock,
  showMode,
  toProductInput,
} from "./product-form-fields";
import { productEditNotice } from "./product-live";

/** Modal de alta y edición de productos. */
export type ProductForm = {
  open: (product?: ProductBody, code?: string) => void;
  fillCode: (code: string) => Promise<void>;
  notify: (change: EntityChangedPayload) => void;
  notifyStock: (id: string, stock: number) => void;
};

type FormState = { editingId: string | null; saving: boolean };
type OnSaved = (product: ProductBody, created: boolean) => void;

function showNotice(form: HTMLFormElement, message: string | null, blocksSave = false): void {
  const notice = form.querySelector<HTMLElement>("[data-aviso-cambio]");
  if (notice) {
    notice.textContent = message ?? "";
    notice.classList.toggle("hidden", message === null);
  }
  const save = form.querySelector<HTMLButtonElement>("[data-guardar]");
  if (save) save.disabled = blocksSave;
}

function bindSave(elements: InventoryElements, state: FormState, onSaved: OnSaved): void {
  bindForm(elements.productForm, async (values) => {
    const id = state.editingId;
    const input = toProductInput(values, id !== null);
    state.saving = true;
    try {
      const saved = id === null ? await createProduct(input) : await updateProduct(id, input);
      elements.productDialog.close();
      showToast(`${productLabel(saved)} ${id === null ? "registrado" : "actualizado"}`);
      onSaved(saved, id === null);
    } finally {
      state.saving = false;
    }
  });
}

function nextEmptyField(form: HTMLFormElement): HTMLElement | null {
  const names = ["name", "price_usd", "stock"];
  const empty = names
    .map((name) => form.elements.namedItem(name))
    .find((input) => input instanceof HTMLInputElement && input.offsetParent !== null && input.value.trim() === "");
  return empty instanceof HTMLElement ? empty : form.querySelector<HTMLElement>("[data-guardar]");
}

async function fillCode(form: HTMLFormElement, state: FormState, code: string): Promise<void> {
  setFieldValue(form, "code", code);
  clearFieldErrors(form, "code");
  const codeInput = form.elements.namedItem("code");
  if (codeInput instanceof Element) flash(codeInput);
  const owner = await getProductByCode(code).catch(() => null);
  if (owner && owner.id !== state.editingId) {
    showFieldErrors(form, { code: `Ya lo usa ${productLabel(owner)}` });
    return;
  }
  nextEmptyField(form)?.focus();
}

/** Conecta el modal. `onSaved` recibe el producto guardado y si era nuevo. */
export function bindProductForm(elements: InventoryElements, onSaved: OnSaved): ProductForm {
  const form = elements.productForm;
  const state: FormState = { editingId: null, saving: false };
  const title = elements.productDialog.querySelector<HTMLElement>("[data-titulo]");
  bindSave(elements, state, onSaved);
  form.addEventListener("input", () => renderPricePreview(form));
  window.addEventListener(MONEY_CHANGE_EVENT, () => renderPricePreview(form));
  elements.productDialog.addEventListener("close", () => (state.editingId = null));
  const open = (product?: ProductBody, code?: string) => {
    form.reset();
    showNotice(form, null);
    state.editingId = product?.id ?? null;
    if (title) title.textContent = product ? "Editar producto" : "Nuevo producto";
    showMode(form, product !== undefined);
    if (product) fillProduct(form, product);
    if (code) setFieldValue(form, "code", code);
    renderPricePreview(form);
    openModal(elements.productDialog);
  };
  const notify = (change: EntityChangedPayload) => {
    const message = state.saving ? null : productEditNotice(change, state.editingId);
    if (message !== null) showNotice(form, message, change.action === "deleted");
  };
  const notifyStock = (id: string, stock: number) => {
    if (id === state.editingId) showCurrentStock(form, stock);
  };
  return { open, fillCode: (code) => fillCode(form, state, code), notify, notifyStock };
}
