import { refuseProduction, refuseUnsafeServer } from "../../seed-demo/src/admin";
import { Api } from "../../seed-demo/src/api";
import { expectEqual, expectSequence } from "./check";
import { activateOwner, linkPhone } from "./devices";
import { createCatalog, expectTotals, sellCash, sellVoidAndPay } from "./flow";
import { EventSocket } from "./socket";

const DEFAULT_SERVER = "http://127.0.0.1:4100";
const SESSION_CLOSED = 4001;
const LIVE = [
  ["rate.changed", "product.changed", "stock.moved", "stock.moved", "customer.changed"],
  ["invoice.created", "stock.moved", "invoice.voided", "stock.moved", "invoice.created", "stock.moved"],
  ["payment.created"],
].flat();

async function run(origin: string): Promise<void> {
  const owner = await activateOwner(new Api(origin));
  const phone = await linkPhone(owner);
  const live = await EventSocket.open(owner.realtimeUrl(), phone.token);
  const catalog = await createCatalog(owner);
  await sellVoidAndPay(owner, catalog);
  expectSequence("B recibe en vivo y en orden", await live.waitForEvents(LIVE.length), LIVE);
  await expectTotals(phone.api, catalog, 6, 2 * 300 - 100);
  const lastSeq = live.events.at(-1)?.seq ?? 0;
  live.close();
  await sellCash(owner, catalog.productId);
  const again = await EventSocket.open(owner.realtimeUrl(lastSeq), phone.token);
  expectSequence("B recibe lo pendiente al reconectar", await again.waitForEvents(2), [
    "invoice.created",
    "stock.moved",
  ]);
  await owner.expect(204, "DELETE", `/devices/${phone.deviceId}`);
  await again.waitForClose(SESSION_CLOSED);
  console.log(`✓ El WebSocket de B se cerró con ${SESSION_CLOSED}`);
  expectEqual("Petición de B tras revocarlo", (await phone.api.request("GET", "/auth/session")).status, 401);
  console.log("Prueba de punta a punta superada");
}

try {
  refuseProduction();
  const origin = new URL(process.argv[2] ?? DEFAULT_SERVER).origin;
  await refuseUnsafeServer(origin);
  await run(origin);
} catch (error) {
  console.error(`✗ ${error instanceof Error ? error.message : error}`);
  process.exit(1);
}
