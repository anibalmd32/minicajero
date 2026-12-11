import { api } from "./api";
import type { CustomerBody } from "./generated/CustomerBody";
import type { CustomerPage } from "./generated/CustomerPage";

export type { CustomerBody } from "./generated/CustomerBody";
export type { CustomerPage } from "./generated/CustomerPage";
export type { DocType } from "./generated/DocType";
export type { EntityChangedPayload } from "./generated/EntityChangedPayload";

/** Criterios del listado: texto (nombre, documento o teléfono), solo deudores y página. */
export type CustomerSearch = { q: string; debtorsOnly: boolean; limit: number; offset: number };

/** Datos del formulario de cliente; el servidor los valida y normaliza. */
export type CustomerInput = {
  first_name: string;
  last_name: string;
  doc_type: string;
  doc_number: string;
  phone: string;
};

const customerPath = (id: string) => `/customers/${encodeURIComponent(id)}`;

/** Busca clientes con su saldo pendiente. */
export function listCustomers(search: CustomerSearch): Promise<CustomerPage> {
  return api.get<CustomerPage>("/customers", {
    q: search.q,
    debtors: search.debtorsOnly ? "true" : undefined,
    limit: search.limit,
    offset: search.offset,
  });
}

/** Un cliente con su saldo. */
export function getCustomer(id: string): Promise<CustomerBody> {
  return api.get<CustomerBody>(customerPath(id));
}

/** Registra un cliente. */
export function createCustomer(input: CustomerInput): Promise<CustomerBody> {
  return api.post<CustomerBody>("/customers", input);
}

/** Reemplaza los datos de un cliente. */
export function updateCustomer(id: string, input: CustomerInput): Promise<CustomerBody> {
  return api.put<CustomerBody>(customerPath(id), input);
}

/** Elimina un cliente. El servidor responde 409 si tiene facturas. */
export function deleteCustomer(id: string): Promise<void> {
  return api.delete(customerPath(id));
}
