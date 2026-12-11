import { describe, expect, test } from "bun:test";
import { createWedgeGuard } from "./keyboard-wedge";

function fakeClock() {
  let now = 0;
  return { now: () => now, advance: (ms: number) => (now += ms) };
}

describe("lector USB", () => {
  test("una ráfaga rápida de dígitos termina en Enter de lector", () => {
    const clock = fakeClock();
    const guard = createWedgeGuard(clock.now);
    for (let i = 0; i < 13; i++) {
      guard.noteKey();
      clock.advance(20);
    }
    expect(guard.isWedgeEnter()).toBe(true);
  });

  test("un humano tecleando despacio no se confunde con el lector", () => {
    const clock = fakeClock();
    const guard = createWedgeGuard(clock.now);
    for (let i = 0; i < 3; i++) {
      guard.noteKey();
      clock.advance(200);
    }
    expect(guard.isWedgeEnter()).toBe(false);
  });

  test("un Enter suelto, sin ráfaga previa, no es de lector", () => {
    const clock = fakeClock();
    const guard = createWedgeGuard(clock.now);
    guard.noteKey();
    expect(guard.isWedgeEnter()).toBe(false);
  });
});
