import { type Api, numberAt, textAt } from "../../seed-demo/src/api";
import { expectEqual } from "./check";

/** Productos y cliente que usa la prueba. */
export interface Catalog {
  productId: string;
  customerId: string;
}

/** A crea un producto (stock 10, $ 3), ajusta −2 y crea un cliente. */
export async function createCatalog(owner: Api): Promise<Catalog> {
  await owner.expect(200, "PUT", "/exchange-rate/manual", { rate: 40 });
  const product = await owner.expect(201, "POST", "/products", { name: "Producto e2e", price_usd: 3, stock: 10 });
  const productId = textAt(product, "id");
  await owner.expect(200, "PATCH", `/products/${productId}/stock`, { delta: -2, reason: "Merma" });
  const customer = { first_name: "Ana", last_name: "Prueba", doc_type: "V", doc_number: `${Date.now()}`.slice(-8) };
  return { productId, customerId: textAt(await owner.expect(201, "POST", "/customers", customer), "id") };
}

/** Venta de contado de una unidad; devuelve el id de la factura. */
export async function sellCash(owner: Api, productId: string): Promise<string> {
  const sale = { payment_type: "cash", items: [{ product_id: productId, quantity: 1 }] };
  return textAt(await owner.expect(201, "POST", "/invoices", sale), "id");
}

/** A vende, anula, vende fiado 2 unidades y abona $ 1. */
export async function sellVoidAndPay(owner: Api, catalog: Catalog): Promise<void> {
  const cash = await sellCash(owner, catalog.productId);
  await owner.expect(200, "POST", `/invoices/${cash}/void`, { reason: "Prueba" });
  const credit = {
    payment_type: "credit",
    customer_id: catalog.customerId,
    items: [{ product_id: catalog.productId, quantity: 2 }],
  };
  const invoice = textAt(await owner.expect(201, "POST", "/invoices", credit), "id");
  await owner.expect(201, "POST", `/invoices/${invoice}/payments`, { amount: 1, currency: "USD" });
}

/** Stock y saldo finales vistos desde B. */
export async function expectTotals(phone: Api, catalog: Catalog, stock: number, balance: number): Promise<void> {
  expectEqual(
    "Stock final",
    numberAt(await phone.expect(200, "GET", `/products/${catalog.productId}`), "stock"),
    stock,
  );
  const customer = await phone.expect(200, "GET", `/customers/${catalog.customerId}`);
  expectEqual("Saldo del cliente", numberAt(customer, "balance_usd_cents"), balance);
}
