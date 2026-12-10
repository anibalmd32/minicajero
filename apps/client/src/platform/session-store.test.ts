import { describe, expect, test } from "bun:test";
import { cachedSessionStore, type SessionStore, WEB_SESSION_STORE } from "./session-store";

function fakeSystem(initial: string | null, failing = false) {
  const state = { token: initial, reads: 0 };
  const fail = () => Promise.reject(new Error("sin almacén"));
  const system: SessionStore = {
    read: async () => {
      state.reads += 1;
      return failing ? fail() : state.token;
    },
    save: async (token) => {
      if (failing) return fail();
      state.token = token;
    },
    clear: async () => {
      if (failing) return fail();
      state.token = null;
    },
  };
  return { system, state };
}

describe("cachedSessionStore", () => {
  test("lee del sistema una sola vez", async () => {
    const { system, state } = fakeSystem("tok");
    const store = cachedSessionStore(system);
    expect(await store.read()).toBe("tok");
    expect(await store.read()).toBe("tok");
    expect(state.reads).toBe(1);
  });

  test("guardar y borrar actualizan el sistema y la copia", async () => {
    const { system, state } = fakeSystem(null);
    const store = cachedSessionStore(system);
    await store.save("nuevo");
    expect(state.token).toBe("nuevo");
    expect(await store.read()).toBe("nuevo");
    await store.clear();
    expect(state.token).toBeNull();
    expect(await store.read()).toBeNull();
  });

  test("si el sistema falla, la sesión sigue en memoria", async () => {
    const store = cachedSessionStore(fakeSystem(null, true).system);
    expect(await store.read()).toBeNull();
    await store.save("tok");
    expect(await store.read()).toBe("tok");
  });
});

describe("WEB_SESSION_STORE", () => {
  test("nunca guarda el token", async () => {
    await WEB_SESSION_STORE.save("tok");
    expect(await WEB_SESSION_STORE.read()).toBeNull();
  });
});
