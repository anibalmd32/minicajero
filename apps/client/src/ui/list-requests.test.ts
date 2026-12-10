import { describe, expect, test } from "bun:test";
import type { ListPage } from "./list-pages";
import { createLatestLoader } from "./list-requests";

type Page = ListPage<string>;

function deferred() {
  const pending = new Map<number, { resolve: (page: Page) => void; reject: (error: unknown) => void }>();
  const offsets: number[] = [];
  const load = (offset: number) => {
    offsets.push(offset);
    return new Promise<Page>((resolve, reject) => pending.set(offset, { resolve, reject }));
  };
  return { load, pending, offsets };
}

const page = (offset: number, items: string[], total = items.length): Page => ({ items, total, limit: 20, offset });

describe("createLatestLoader", () => {
  test("una respuesta vieja que llega después de una nueva se descarta", async () => {
    const { load, pending } = deferred();
    const loader = createLatestLoader(load);
    const forA = loader(0);
    const forAb = loader(20);
    pending.get(20)?.resolve(page(20, ["ab"], 21));
    pending.get(0)?.resolve(page(0, ["a", "ab"], 21));
    expect(await forAb).toEqual({ page: page(20, ["ab"], 21) });
    expect(await forA).toBeNull();
  });

  test("el error de una petición vieja tampoco cuenta", async () => {
    const { load, pending } = deferred();
    const loader = createLatestLoader(load);
    const old = loader(0);
    const latest = loader(20);
    pending.get(0)?.reject(new Error("vieja"));
    pending.get(20)?.reject(new Error("nueva"));
    expect(await old).toBeNull();
    expect(await latest).toMatchObject({ error: { message: "nueva" } });
  });
});

describe("createLatestLoader: página más allá del final", () => {
  test("si la página quedó más allá del final, carga la última con elementos", async () => {
    const offsets: number[] = [];
    const loader = createLatestLoader(async (offset: number) => {
      offsets.push(offset);
      return offset === 40 ? page(40, [], 40) : page(offset, ["último"], 40);
    });
    expect(await loader(40)).toEqual({ page: page(20, ["último"], 40) });
    expect(offsets).toEqual([40, 20]);
  });

  test("un listado vacío no se vuelve a pedir", async () => {
    const offsets: number[] = [];
    const loader = createLatestLoader(async (offset: number) => {
      offsets.push(offset);
      return page(offset, []);
    });
    expect(await loader(0)).toEqual({ page: page(0, []) });
    expect(offsets).toEqual([0]);
  });
});
