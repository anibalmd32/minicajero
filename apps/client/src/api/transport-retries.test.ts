import { describe, expect, test } from "bun:test";
import { createTransport } from "./transport";
import { fakeConfig, header, jsonResponse } from "./transport-fakes";

const SALE = { method: "POST", path: "/invoices", body: { items: [{ product_id: "p1", quantity: 1 }] } } as const;
const keysOf = (calls: Parameters<typeof header>[0][]) => calls.map((call) => header(call, "Idempotency-Key"));
const failed = (promise: Promise<unknown>) => promise.then(() => null).catch((error: unknown) => error);

describe("createTransport: rutas que el servidor no protege con Idempotency-Key", () => {
  test("entrar, activar y vincular se envían una sola vez aunque falle la red", async () => {
    const { config, calls, sleeps } = fakeConfig([new TypeError("red"), jsonResponse(201, {})]);
    const login = createTransport(config)({ method: "POST", path: "/auth/login", body: {}, safeToRepeat: false });
    expect(await failed(login)).toMatchObject({ status: 0 });
    expect(calls).toHaveLength(1);
    expect(sleeps).toEqual([]);
  });

  test("al repetirlas a mano llevan otra clave: el servidor no recuerda la anterior", async () => {
    const { config, calls } = fakeConfig([new TypeError("red"), jsonResponse(201, {})]);
    const transport = createTransport(config);
    const link = { method: "POST", path: "/auth/link", body: { code: "AB12CD34" }, safeToRepeat: false } as const;
    await failed(transport(link));
    await transport(link);
    expect(keysOf(calls)).toEqual(["clave-1", "clave-2"]);
  });
});

describe("createTransport: resultado desconocido", () => {
  test("un 409 con Retry-After espera y repite con la misma clave", async () => {
    const busy = jsonResponse(409, { error: "en curso" }, { "retry-after": "1" });
    const done = jsonResponse(201, { id: "f1" }, { "idempotent-replayed": "true" });
    const { config, calls, sleeps } = fakeConfig([new TypeError("red"), busy, done]);
    const response = await createTransport(config)(SALE);
    expect(response).toEqual({ data: { id: "f1" }, replayed: true });
    expect(keysOf(calls)).toEqual(["clave-1", "clave-1", "clave-1"]);
    expect(sleeps).toEqual([400, 1000]);
  });

  test("un 409 sin Retry-After es un error final y no se repite", async () => {
    const { config, calls } = fakeConfig([jsonResponse(409, { error: "Sin stock" }), jsonResponse(201, {})]);
    expect(await failed(createTransport(config)(SALE))).toMatchObject({ status: 409, message: "Sin stock" });
    expect(calls).toHaveLength(1);
  });
});

describe("createTransport: repetir a mano una mutación sin respuesta", () => {
  test("la misma venta repetida tras quedar sin respuesta usa la misma clave y no otra", async () => {
    const lost = [new TypeError("a"), new TypeError("b"), new TypeError("c")];
    const { config, calls } = fakeConfig([
      ...lost,
      jsonResponse(201, {}),
      jsonResponse(201, {}),
      jsonResponse(201, {}),
    ]);
    const transport = createTransport(config);
    expect(await failed(transport(SALE))).toMatchObject({ status: 0 });
    await transport({ ...SALE, body: { items: [] } });
    await transport(SALE);
    await transport(SALE);
    expect(keysOf(calls.slice(3))).toEqual(["clave-2", "clave-1", "clave-3"]);
  });

  test("un error definitivo hace olvidar la clave pendiente", async () => {
    const lost = [new TypeError("a"), new TypeError("b"), new TypeError("c")];
    const { config, calls } = fakeConfig([...lost, jsonResponse(400, { error: "Revisa" }), jsonResponse(201, {})]);
    const transport = createTransport(config);
    await failed(transport(SALE));
    await failed(transport(SALE));
    await transport(SALE);
    expect(keysOf(calls.slice(3))).toEqual(["clave-1", "clave-2"]);
  });
});

describe("createTransport: plazo", () => {
  test("cada intento lleva la señal del plazo, propio o por defecto", async () => {
    const { config, calls, timeouts } = fakeConfig([jsonResponse(200, {}), jsonResponse(200, {})]);
    const transport = createTransport(config);
    await transport({ method: "GET", path: "/products" });
    await transport({ method: "GET", path: "/export", timeoutMs: 600_000 });
    expect(timeouts).toEqual([20_000, 600_000]);
    expect(calls[0]?.init.signal).toBeInstanceOf(AbortSignal);
  });

  test("un plazo vencido cuenta como falta de conexión", async () => {
    const aborted = AbortSignal.abort();
    const { config } = fakeConfig([], {
      retry: { attempts: 1, delayMs: () => 0 },
      abortAfter: () => aborted,
      fetch: (_url, init) => Promise.reject(init.signal?.aborted ? new DOMException("plazo", "TimeoutError") : null),
    });
    expect(await failed(createTransport(config)({ method: "GET", path: "/products" }))).toMatchObject({ status: 0 });
  });
});

describe("createTransport: cuerpos inesperados", () => {
  test("un 200 que no es JSON (portal cautivo) no pasa por respuesta de la API", async () => {
    const portal = new Response("<html>Inicia sesión en el wifi</html>", { headers: { "content-type": "text/html" } });
    const { config } = fakeConfig([portal], { retry: { attempts: 1, delayMs: () => 0 } });
    expect(await failed(createTransport(config)({ method: "GET", path: "/auth/session" }))).toMatchObject({
      status: 0,
    });
  });

  test("una respuesta cortada a medias cuenta como falta de conexión", async () => {
    const cut = new Response(new ReadableStream({ start: (stream) => stream.error(new TypeError("corte")) }));
    const { config } = fakeConfig([cut], { retry: { attempts: 1, delayMs: () => 0 } });
    expect(await failed(createTransport(config)({ method: "GET", path: "/products" }))).toMatchObject({ status: 0 });
  });
});
