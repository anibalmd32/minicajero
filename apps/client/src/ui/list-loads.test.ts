import { describe, expect, test } from "bun:test";
import { deferred, page } from "./list-fakes";
import { createListLoads } from "./list-requests";

function loadsHarness() {
  const { load, pending, offsets } = deferred();
  const log: string[] = [];
  let shown: number | null = null;
  const loads = createListLoads<string>({
    load,
    shown: () => shown,
    onStart: (quiet) => log.push(quiet ? "silenciosa" : "cargando"),
    onOutcome: (outcome, quiet) => {
      if ("page" in outcome) shown = outcome.page.offset;
      log.push("page" in outcome ? `página ${outcome.page.offset}` : `error${quiet ? " silencioso" : ""}`);
    },
  });
  const answer = (offset: number) => pending.get(offset)?.resolve(page(offset, ["x"], 100));
  return { loads, pending, offsets, log, answer };
}

const tick = () => new Promise<void>((resolve) => setTimeout(resolve, 0));

describe("createListLoads: avisos en vivo durante una carga del usuario", () => {
  test("refresh no pisa la búsqueda en curso y recarga una sola vez al terminar", async () => {
    const { loads, offsets, log, answer } = loadsHarness();
    void loads.go(40, false);
    void loads.refresh();
    void loads.refresh();
    void loads.refresh();
    expect(offsets).toEqual([40]);
    answer(40);
    await tick();
    expect(offsets).toEqual([40, 40]);
    expect(log).toEqual(["cargando", "página 40", "silenciosa"]);
  });

  test("la promesa de refresh se cumple cuando la lista ya muestra los datos nuevos", async () => {
    const { loads, log, answer } = loadsHarness();
    void loads.go(0, false);
    let settled = false;
    void loads.refresh().then(() => {
      settled = true;
    });
    answer(0);
    await tick();
    expect(settled).toBe(false);
    answer(0);
    await tick();
    expect(settled).toBe(true);
    expect(log.at(-1)).toBe("página 0");
  });
});

describe("createListLoads: recargas silenciosas", () => {
  test("sin carga en curso, refresh recarga la página que se ve", async () => {
    const { loads, offsets, answer } = loadsHarness();
    void loads.go(20, false);
    answer(20);
    await tick();
    void loads.refresh();
    expect(offsets).toEqual([20, 20]);
    expect(loads.busy()).toBe(true);
    answer(20);
    await tick();
    expect(loads.busy()).toBe(false);
  });

  test("el usuario cambia de página durante una recarga silenciosa: gana su página", async () => {
    const { loads, log, answer } = loadsHarness();
    void loads.go(0, false);
    answer(0);
    await tick();
    void loads.refresh();
    void loads.go(20, false);
    answer(0);
    answer(20);
    await tick();
    expect(log.at(-1)).toBe("página 20");
    expect(log.filter((entry) => entry === "página 0")).toHaveLength(1);
  });
});

describe("createListLoads: fallos", () => {
  test("una recarga silenciosa que falla avisa como silenciosa, para no borrar lo que se ve", async () => {
    const { loads, pending, log, answer } = loadsHarness();
    void loads.go(0, false);
    answer(0);
    await tick();
    void loads.refresh();
    pending.get(0)?.reject(new Error("sin red"));
    await tick();
    expect(log.at(-1)).toBe("error silencioso");
  });
});
