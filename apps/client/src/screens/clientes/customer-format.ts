import type { CustomerBody } from "../../api/customers";

const VE_LOCAL_PHONE = /^(0\d{3})(\d{7})$/;

/** Nombre completo: `Nombre Apellidos`. */
export function customerFullName(customer: Pick<CustomerBody, "first_name" | "last_name">): string {
  return `${customer.first_name} ${customer.last_name}`.trim();
}

/** Número de documento como se edita, sin el tipo: `J-01234567-8` → `01234567-8`. */
export function editableDocNumber(customer: Pick<CustomerBody, "doc_type" | "document">): string {
  const prefix = `${customer.doc_type}-`;
  return customer.document.startsWith(prefix) ? customer.document.slice(prefix.length) : customer.document;
}

/** Teléfono venezolano con guion: `04121234567` → `0412-1234567`. Otros formatos quedan igual. */
export function formatPhone(phone: string | null): string {
  if (!phone) return "";
  const match = VE_LOCAL_PHONE.exec(phone);
  return match ? `${match[1]}-${match[2]}` : phone;
}

/** Indica si el cliente debe algo. */
export function owes(customer: Pick<CustomerBody, "balance_usd_cents">): boolean {
  return customer.balance_usd_cents > 0;
}
