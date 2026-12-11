import type { PaymentType } from "../../../api/generated/PaymentType";

export type { PaymentType } from "../../../api/generated/PaymentType";

/** Máximo de unidades de un producto en una venta (igual que el servidor). */
export const MAX_LINE_QUANTITY = 1_000_000;

/** Máximo de líneas por venta (igual que el servidor). */
export const MAX_SALE_LINES = 200;

/** Línea del carrito con los datos del producto conocidos al agregarlo o al refrescarlo. */
export type CartLine = {
  product_id: string;
  code: string | null;
  name: string;
  price_usd_cents: number;
  stock: number;
  quantity: number;
};

/** Cliente elegido para la venta (resumen suficiente para mostrarlo sin consultar la API). */
export type CartCustomer = {
  id: string;
  name: string;
  document: string;
  balance_usd_cents: number;
};

/** Venta en curso: líneas, cliente (`null` = consumidor final) y condición de pago. */
export type Cart = {
  lines: CartLine[];
  customer: CartCustomer | null;
  payment_type: PaymentType;
};

/** Datos de producto necesarios para agregarlo o refrescar su línea. */
export type CartProduct = Pick<CartLine, "code" | "name" | "price_usd_cents" | "stock"> & { id: string };

/** Resultado de agregar un producto: `added`, `no_stock`, `max_reached` (ya está todo el stock) o `too_many_lines`. */
export type AddResult = "added" | "no_stock" | "max_reached" | "too_many_lines";

/** Totales de la venta. Los montos en Bs son `null` si no hay tasa. */
export type CartTotals = {
  units: number;
  subtotal_usd_cents: number;
  tax_usd_cents: number;
  total_usd_cents: number;
  subtotal_bs_cents: number | null;
  tax_bs_cents: number | null;
  total_bs_cents: number | null;
};

/** Moneda en que el cliente entrega el dinero de una venta de contado. */
export type ReceivedCurrency = "USD" | "VES";

/** Vuelto de una venta de contado en ambas monedas; negativo si lo recibido no alcanza (lo que falta). */
export type ChangeDue = { usd_cents: number; bs_cents: number };

/** Cuerpo de `POST /invoices` con los valores que vio el operador. */
export type SaleInput = {
  payment_type: PaymentType;
  customer_id: string | null;
  items: { product_id: string; quantity: number; unit_price_usd_cents: number }[];
  expected_rate: number | null;
  expected_tax_percent: number;
  notes?: string | null;
};
