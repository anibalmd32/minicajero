import { createActivationKey, refuseProduction, refuseUnsafeServer } from "./admin";
import { Api, textAt } from "./api";
import {
  DEMO_ACCOUNT,
  DEMO_CUSTOMERS,
  DEMO_PRODUCTS,
  DEMO_RATE,
  DEMO_SALES,
  DEMO_SETTINGS,
  type DemoSale,
} from "./demo-data";

const DEFAULT_SERVER = "http://127.0.0.1:4100";

async function createAll(api: Api, path: string, records: object[]): Promise<string[]> {
  const ids: string[] = [];
  for (const record of records) ids.push(textAt(await api.expect(201, "POST", path, record), "id"));
  return ids;
}

function idAt(ids: string[], index: number): string {
  const id = ids[index];
  if (id === undefined) throw new Error(`No existe el registro de demo ${index}`);
  return id;
}

async function createSale(api: Api, sale: DemoSale, products: string[], customers: string[]): Promise<void> {
  const invoice = await api.expect(201, "POST", "/invoices", {
    payment_type: sale.payment_type,
    customer_id: sale.customer_index === undefined ? undefined : idAt(customers, sale.customer_index),
    items: sale.items.map((item) => ({ product_id: idAt(products, item.product_index), quantity: item.quantity })),
  });
  const id = textAt(invoice, "id");
  if (sale.payment_usd) {
    await api.expect(201, "POST", `/invoices/${id}/payments`, { amount: sale.payment_usd, currency: "USD" });
  }
  if (sale.void) await api.expect(200, "POST", `/invoices/${id}/void`, { reason: "Error de cantidad" });
}

async function activate(server: Api): Promise<Api> {
  const key = await createActivationKey();
  const activated = await server.request("POST", "/auth/activate", { key, ...DEMO_ACCOUNT });
  if (activated.status === 409) {
    throw new Error(`La cuenta ${DEMO_ACCOUNT.email} ya existe: ejecuta bun run db:reset y reinicia el servidor`);
  }
  if (activated.status !== 201) throw new Error(`Activación: ${activated.status} ${JSON.stringify(activated.body)}`);
  return server.withToken(textAt(activated.body, "token"));
}

async function seed(origin: string): Promise<void> {
  const started = performance.now();
  const api = await activate(new Api(origin));
  await api.expect(200, "PUT", "/settings", DEMO_SETTINGS);
  await api.expect(200, "PUT", "/exchange-rate/manual", { rate: DEMO_RATE });
  const products = await createAll(api, "/products", DEMO_PRODUCTS);
  const customers = await createAll(api, "/customers", DEMO_CUSTOMERS);
  for (const sale of DEMO_SALES) await createSale(api, sale, products, customers);
  const seconds = ((performance.now() - started) / 1000).toFixed(1);
  console.log(
    `Demo lista en ${seconds} s: ${products.length} productos, ${customers.length} clientes, ${DEMO_SALES.length} ventas`,
  );
  console.log(`Entra con ${DEMO_ACCOUNT.email} (contraseña en tools/seed-demo/src/demo-data.ts)`);
}

try {
  refuseProduction();
  const origin = new URL(process.argv[2] ?? DEFAULT_SERVER).origin;
  await refuseUnsafeServer(origin);
  await seed(origin);
} catch (error) {
  console.error(error instanceof Error ? error.message : error);
  process.exit(1);
}
