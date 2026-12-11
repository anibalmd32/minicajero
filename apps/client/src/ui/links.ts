const withId = (path: string, param: string, id: string) => `${path}?${param}=${encodeURIComponent(id)}`;

/** Estado de cuenta de un cliente. */
export const customerStatementUrl = (id: string) => withId("/cliente", "id", id);

/** Detalle de una factura. */
export const invoiceUrl = (id: string) => withId("/factura", "id", id);

/** Inventario con el historial de un producto abierto. */
export const productUrl = (id: string) => withId("/inventario", "producto", id);
