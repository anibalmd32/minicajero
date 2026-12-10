import { type ApiResult, ProbeApi, textAt } from "./api";
import { assertExpectations } from "./expectations";
import { openProbeSocket, pause } from "./socket";

const USAGE = "Uso: bun tools/realtime-probe/src/index.ts <url del servidor> <token del dueño>";
const SETTLE_MS = 1500;

function expectStatus(step: string, result: ApiResult, status: number): void {
  console.log(`${step}: ${result.status}`);
  if (result.status !== status) throw new Error(`${step} respondió ${result.status}: ${JSON.stringify(result.body)}`);
}

async function linkPhone(owner: ProbeApi): Promise<{ token: string; deviceId: string }> {
  const code = await owner.request("POST", "/devices/link-codes");
  expectStatus("Código de vínculo", code, 201);
  const linked = await owner.withToken("").request("POST", "/auth/link", {
    code: textAt(code.body, "code"),
    device_name: "Sonda de tiempo real",
    platform: "android",
  });
  expectStatus("Vínculo", linked, 201);
  return { token: textAt(linked.body, "token"), deviceId: textAt(linked.body, "session", "device", "id") };
}

async function main(): Promise<void> {
  const [baseUrl, token] = process.argv.slice(2);
  if (!baseUrl || !token) throw new Error(USAGE);
  const owner = new ProbeApi(baseUrl.replace(/\/$/, ""), token);
  expectStatus("Sesión del dueño", await owner.request("GET", "/auth/session"), 200);
  const first = await openProbeSocket(owner.realtimeUrl(), token, "dueño");
  const phone = await linkPhone(owner);
  const second = await openProbeSocket(owner.realtimeUrl(), phone.token, "sonda");
  await pause(SETTLE_MS);
  expectStatus("Revocar la sonda", await owner.request("DELETE", `/devices/${phone.deviceId}`), 204);
  await pause(SETTLE_MS);
  first.socket.close();
  second.socket.close();
  assertExpectations(first, second);
}

main().catch((error: unknown) => {
  console.error(error instanceof Error ? error.message : error);
  process.exit(1);
});
