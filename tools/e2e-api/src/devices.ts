import { createActivationKey } from "../../seed-demo/src/admin";
import { type Api, textAt } from "../../seed-demo/src/api";

/** Dispositivo A (dueño) recién activado con un negocio nuevo. */
export async function activateOwner(server: Api): Promise<Api> {
  const body = {
    key: await createActivationKey(),
    email: `e2e-${Date.now()}-${crypto.randomUUID().slice(0, 8)}@minicajero.test`,
    password: "prueba-e2e-2026",
    business_name: "Prueba de punta a punta",
    device_name: "Dispositivo A",
    platform: "windows",
  };
  return server.withToken(textAt(await server.expect(201, "POST", "/auth/activate", body), "token"));
}

/** Dispositivo B vinculado con un código de A. */
export async function linkPhone(owner: Api): Promise<{ api: Api; token: string; deviceId: string }> {
  const code = textAt(await owner.expect(201, "POST", "/devices/link-codes"), "code");
  const body = { code, device_name: "Dispositivo B", platform: "android" };
  const linked = await owner.withToken("").expect(201, "POST", "/auth/link", body);
  const token = textAt(linked, "token");
  return { api: owner.withToken(token), token, deviceId: textAt(linked, "session", "device", "id") };
}
