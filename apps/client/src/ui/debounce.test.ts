import { describe, expect, test } from "bun:test";
import { debounce } from "./debounce";

const wait = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));

describe("debounce", () => {
  test("ejecuta una vez tras la pausa", async () => {
    let calls = 0;
    const run = debounce(() => calls++, 20);
    run();
    run();
    run();
    expect(calls).toBe(0);
    await wait(40);
    expect(calls).toBe(1);
  });

  test("flush ejecuta ya y cancel descarta", async () => {
    let calls = 0;
    const run = debounce(() => calls++, 20);
    run();
    run.flush();
    expect(calls).toBe(1);
    run();
    run.cancel();
    await wait(40);
    expect(calls).toBe(1);
  });
});
