import { describe, expect, test } from "bun:test";
import { platformFrom } from "./runtime";

const ANDROID_AGENT = "Mozilla/5.0 (Linux; Android 15; Pixel 8) AppleWebKit/537.36 Chrome/131.0 Mobile Safari/537.36";
const WINDOWS_AGENT =
  "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/131.0 Safari/537.36 Edg/131.0";

describe("platformFrom", () => {
  test("fuera de Tauri siempre es web", () => {
    expect(platformFrom(false, ANDROID_AGENT)).toBe("web");
  });

  test("dentro de Tauri distingue Android de Windows", () => {
    expect(platformFrom(true, ANDROID_AGENT)).toBe("android");
    expect(platformFrom(true, WINDOWS_AGENT)).toBe("windows");
  });
});
