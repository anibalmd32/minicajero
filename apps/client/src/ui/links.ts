const withId = (path: string, param: string, id: string) => `${path}?${param}=${encodeURIComponent(id)}`;

/** Estado de cuenta de un cliente. */
export const customerStatementUrl = (id: string) => withId("/cliente", "id", id);

/** Detalle de una factura. */
export const invoiceUrl = (id: string) => withId("/factura", "id", id);

/** Inventario con el historial de un producto abierto. */
export const productUrl = (id: string) => withId("/inventario", "producto", id);

/** Vista imprimible de una factura; `autoPrint` abre el diálogo de impresión al cargar. */
export const invoicePrintUrl = (id: string, autoPrint = false) =>
  `${withId("/factura/imprimir", "id", id)}${autoPrint ? "&auto=1" : ""}`;

/** Vista imprimible del estado de cuenta de un cliente. */
export const customerPrintUrl = (id: string) => withId("/cliente/imprimir", "id", id);

/** Configuración, en la sección de la tasa. */
export const RATE_SETTINGS_URL = "/configuracion#tasa";
