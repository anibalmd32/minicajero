import { describe, expect, test } from "bun:test";
import { type CursorStorage, createCursor, cursorKey } from "./cursor";

function memoryStorage(initial: Record<string, string> = {}): CursorStorage & { data: Record<string, string> } {
  const data = { ...initial };
  return {
    data,
    getItem: (key) => data[key] ?? null,
    setItem: (key, value) => {
      data[key] = value;
    },
  };
}

describe("createCursor", () => {
  test("parte del último guardado y descarta eventos repetidos o viejos", () => {
    const storage = memoryStorage({ [cursorKey("b1")]: "10" });
    const cursor = createCursor(storage, "b1");
    expect(cursor.current()).toBe(10);
    expect(cursor.advance(10)).toBe(false);
    expect(cursor.advance(7)).toBe(false);
    expect(cursor.advance(11)).toBe(true);
    expect(cursor.advance(11)).toBe(false);
    expect(cursor.current()).toBe(11);
  });
});

describe("createCursor: valores", () => {
  test("nunca retrocede y no acepta valores inválidos", () => {
    const cursor = createCursor(memoryStorage(), "b1");
    expect(cursor.current()).toBeNull();
    expect(cursor.advance(5)).toBe(true);
    expect(cursor.advance(Number.NaN)).toBe(false);
    expect(cursor.advance(4.5)).toBe(false);
    expect(cursor.current()).toBe(5);
  });

  test("dos pestañas no se pisan el cursor", () => {
    const storage = memoryStorage();
    const first = createCursor(storage, "b1");
    const second = createCursor(storage, "b1");
    first.advance(20);
    second.advance(12);
    expect(storage.data[cursorKey("b1")]).toBe("20");
    expect(second.current()).toBe(12);
    expect(second.advance(13)).toBe(true);
    expect(storage.data[cursorKey("b1")]).toBe("20");
  });
});

describe("createCursor entre pestañas y negocios", () => {
  test("cada negocio tiene su propio cursor", () => {
    const storage = memoryStorage();
    createCursor(storage, "b1").advance(9);
    expect(createCursor(storage, "b2").current()).toBeNull();
  });
});
