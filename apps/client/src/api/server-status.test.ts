import { describe, expect, test } from "bun:test";
import { isServerReachable, onServerStatus, reportServerStatus, waitForServer } from "./server-status";

describe("server-status", () => {
  test("avisa solo de los cambios y espera a que vuelva", async () => {
    const seen: boolean[] = [];
    const cancel = onServerStatus((now) => seen.push(now));
    reportServerStatus(false);
    reportServerStatus(false);
    expect(isServerReachable()).toBe(false);
    const back = waitForServer();
    reportServerStatus(true);
    await back;
    cancel();
    reportServerStatus(false);
    reportServerStatus(true);
    expect(seen).toEqual([false, true]);
  });
});
