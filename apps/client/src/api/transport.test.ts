import { describe, expect, test } from "bun:test";
import { ApiError } from "./api-error";
import { createTransport } from "./transport";
import { fakeConfig, header, jsonResponse } from "./transport-fakes";

describe("createTransport: Idempotency-Key", () => {
  test("una mutación reintentada envía la misma Idempotency-Key", async () => {
    const { config, calls, sleeps } = fakeConfig([new TypeError("red"), jsonResponse(503, {}), jsonResponse(201, {})]);
    await createTransport(config)({ method: "POST", path: "/invoices", body: { items: [] } });
    expect(calls).toHaveLength(3);
    expect(calls.map((call) => header(call, "Idempotency-Key"))).toEqual(["clave-1", "clave-1", "clave-1"]);
    expect(sleeps).toEqual([400, 1200]);
  });

  test("dos mutaciones distintas usan claves distintas y una clave dada se respeta", async () => {
    const { config, calls } = fakeConfig([jsonResponse(200, {}), jsonResponse(200, {}), jsonResponse(200, {})]);
    const transport = createTransport(config);
    await transport({ method: "PATCH", path: "/devices/1", body: { name: "Caja" } });
    await transport({ method: "DELETE", path: "/devices/1" });
    await transport({ method: "POST", path: "/x", idempotencyKey: "fija" });
    expect(calls.map((call) => header(call, "Idempotency-Key"))).toEqual(["clave-1", "clave-2", "fija"]);
  });

  test("las lecturas no llevan Idempotency-Key", async () => {
    const { config, calls } = fakeConfig([jsonResponse(200, { ok: true })]);
    const response = await createTransport(config)<{ ok: boolean }>({ method: "GET", path: "/health" });
    expect(response.data).toEqual({ ok: true });
    expect(header(calls[0], "Idempotency-Key")).toBeNull();
  });
});

describe("createTransport: sesión", () => {
  test("en web envía la cookie y ninguna cabecera Authorization", async () => {
    const { config, calls } = fakeConfig([jsonResponse(200, {})]);
    await createTransport(config)({ method: "GET", path: "/auth/session", query: { a: "1" } });
    expect(calls[0]?.url).toBe("/api/v1/auth/session?a=1");
    expect(calls[0]?.init.credentials).toBe("include");
    expect(header(calls[0], "Authorization")).toBeNull();
  });

  test("en Tauri usa la URL de la API y el token Bearer", async () => {
    const { config, calls } = fakeConfig([jsonResponse(200, {})], {
      baseUrl: "https://api.minicajero.test",
      credentials: "omit",
      token: async () => "tok",
    });
    await createTransport(config)({ method: "POST", path: "/auth/logout" });
    expect(calls[0]?.url).toBe("https://api.minicajero.test/api/v1/auth/logout");
    expect(calls[0]?.init.credentials).toBe("omit");
    expect(header(calls[0], "Authorization")).toBe("Bearer tok");
  });
});

describe("createTransport: respuestas", () => {
  test("marca las respuestas repetidas por idempotencia", async () => {
    const { config } = fakeConfig([jsonResponse(201, { id: 1 }, { "idempotent-replayed": "true" })]);
    const response = await createTransport(config)({ method: "POST", path: "/invoices", body: {} });
    expect(response.replayed).toBe(true);
  });

  test("no reintenta los errores del servidor que no son de conexión", async () => {
    const { config, calls } = fakeConfig([jsonResponse(409, { error: "Sin stock", details: { qty: "Máximo 2" } })]);
    const failure = createTransport(config)({ method: "POST", path: "/invoices", body: {} });
    expect(await failure.catch((error: unknown) => error)).toEqual(new ApiError(409, "Sin stock", { qty: "Máximo 2" }));
    expect(calls).toHaveLength(1);
  });

  test("tras agotar los intentos lanza un error de conexión", async () => {
    const { config, calls } = fakeConfig([new TypeError("a"), new TypeError("b"), new TypeError("c")]);
    const failure = createTransport(config)({ method: "GET", path: "/health" });
    expect(await failure.catch((error: unknown) => error)).toMatchObject({ status: 0 });
    expect(calls).toHaveLength(3);
  });
});
