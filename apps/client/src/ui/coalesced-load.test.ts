import { expect, test } from "bun:test";
import { createCoalescedLoad } from "./coalesced-load";

function manualTimers() {
  let pending: (() => void) | null = null;
  return {
    timers: { set: (run: () => void) => (pending = run) },
    flush: () => pending?.(),
  };
}

test("una ráfaga de avisos cuesta una sola carga", async () => {
  let loads = 0;
  const clock = manualTimers();
  const loader = createCoalescedLoad(async () => void loads++, 2000, clock.timers);
  const done = Promise.all([loader.request(), loader.request(), loader.request()]);
  clock.flush();
  await done;
  expect(loads).toBe(1);
});

test("un aviso durante una carga provoca una sola carga más al terminar", async () => {
  let loads = 0;
  let release: () => void = () => undefined;
  const loader = createCoalescedLoad(() => {
    loads++;
    return loads === 1 ? new Promise<void>((resolve) => (release = resolve)) : Promise.resolve();
  });
  const first = loader.now();
  void loader.now();
  void loader.now();
  release();
  await first;
  expect(loads).toBe(2);
});
