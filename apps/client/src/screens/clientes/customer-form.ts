import type { CustomerBody, CustomerInput, EntityChangedPayload } from "../../api/customers";
import { createCustomer, updateCustomer } from "../../api/customers";
import { bindForm } from "../../ui/form/bind-form";
import type { FormValues } from "../../ui/form/form-values";
import { openModal } from "../../ui/modal";
import { showToast } from "../../ui/toast";
import { customerFullName, editableDocNumber, formatPhone } from "./customer-format";
import { editNotice } from "./customer-live";
import type { CustomerElements } from "./elements";

/** Modal de alta y edición. `notify` recibe los cambios de otros dispositivos. */
export type CustomerForm = { open: (customer?: CustomerBody) => void; notify: (change: EntityChangedPayload) => void };

function toInput(values: FormValues): CustomerInput {
  return {
    first_name: values.first_name ?? "",
    last_name: values.last_name ?? "",
    doc_type: values.doc_type ?? "V",
    doc_number: values.doc_number ?? "",
    phone: values.phone ?? "",
  };
}

function setField(form: HTMLFormElement, name: string, value: string): void {
  const field = form.elements.namedItem(name);
  if (field instanceof HTMLInputElement || field instanceof HTMLSelectElement) field.value = value;
}

function fill(form: HTMLFormElement, customer: CustomerBody): void {
  setField(form, "first_name", customer.first_name);
  setField(form, "last_name", customer.last_name);
  setField(form, "doc_type", customer.doc_type);
  setField(form, "doc_number", editableDocNumber(customer));
  setField(form, "phone", formatPhone(customer.phone));
}

function showNotice(elements: CustomerElements, message: string | null, blocksSave = false): void {
  const notice = elements.form.querySelector<HTMLElement>("[data-aviso-cambio]");
  if (notice) {
    notice.textContent = message ?? "";
    notice.classList.toggle("hidden", message === null);
  }
  const save = elements.form.querySelector<HTMLButtonElement>("[data-guardar]");
  if (save) save.disabled = blocksSave;
}

type FormState = { editingId: string | null; saving: boolean };
type OnSaved = (customer: CustomerBody, created: boolean) => void;

function bindSave(elements: CustomerElements, state: FormState, onSaved: OnSaved): void {
  bindForm(elements.form, async (values) => {
    const id = state.editingId;
    state.saving = true;
    try {
      const saved = id === null ? await createCustomer(toInput(values)) : await updateCustomer(id, toInput(values));
      elements.dialog.close();
      showToast(`${customerFullName(saved)} (${saved.document}) ${id === null ? "registrado" : "actualizado"}`);
      onSaved(saved, id === null);
    } finally {
      state.saving = false;
    }
  });
}

/** Conecta el modal. `onSaved` recibe el cliente guardado y si era nuevo. */
export function bindCustomerForm(elements: CustomerElements, onSaved: OnSaved): CustomerForm {
  const state: FormState = { editingId: null, saving: false };
  const title = elements.dialog.querySelector<HTMLElement>("[data-titulo]");
  bindSave(elements, state, onSaved);
  elements.dialog.addEventListener("close", () => {
    state.editingId = null;
  });
  const open = (customer?: CustomerBody) => {
    elements.form.reset();
    showNotice(elements, null);
    state.editingId = customer?.id ?? null;
    if (title) title.textContent = customer ? "Editar cliente" : "Nuevo cliente";
    if (customer) fill(elements.form, customer);
    openModal(elements.dialog);
  };
  const notify = (change: EntityChangedPayload) => {
    const message = state.saving ? null : editNotice(change, state.editingId);
    if (message !== null) showNotice(elements, message, change.action === "deleted");
  };
  return { open, notify };
}
