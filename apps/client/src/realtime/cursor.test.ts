import { describe, expect, test } from "bun:test";
import { memoryStorage } from "./connection-fakes";
import { createCursor, cursorKey } from "./cursor";

const KEY = cursorKey("b1");

describe("createCursor: avance", () => {
  test("parte de lo que la pestaña procesó y descarta eventos repetidos o viejos", () => {
    const cursor = createCursor(memoryStorage({ [KEY]: "10" }), memoryStorage({ [KEY]: "40" }), "b1");
    expect(cursor.current()).toBe(10);
    expect(cursor.advance(10)).toBe(false);
    expect(cursor.advance(7)).toBe(false);
    expect(cursor.advance(11)).toBe(true);
    expect(cursor.advance(11)).toBe(false);
    expect(cursor.current()).toBe(11);
  });

  test("advance nunca retrocede y no acepta valores inválidos", () => {
    const cursor = createCursor(memoryStorage(), memoryStorage(), "b1");
    expect(cursor.current()).toBeNull();
    expect(cursor.advance(5)).toBe(true);
    expect(cursor.advance(Number.NaN)).toBe(false);
    expect(cursor.advance(4.5)).toBe(false);
    expect(cursor.current()).toBe(5);
  });

  test("al cambiar de página la pestaña sigue desde su propio cursor", () => {
    const tab = memoryStorage();
    const shared = memoryStorage();
    createCursor(tab, shared, "b1").advance(12);
    shared.setItem(KEY, "30");
    const nextPage = createCursor(tab, shared, "b1");
    expect(nextPage.current()).toBe(12);
    expect(nextPage.takeFreshStart()).toBe(false);
  });
});

describe("createCursor: pestañas y negocios", () => {
  test("dos pestañas no se pisan el cursor", () => {
    const shared = memoryStorage();
    const first = createCursor(memoryStorage(), shared, "b1");
    const second = createCursor(memoryStorage(), shared, "b1");
    first.advance(20);
    second.advance(12);
    expect(shared.data[KEY]).toBe("20");
    expect(second.current()).toBe(12);
    expect(second.advance(13)).toBe(true);
    expect(shared.data[KEY]).toBe("20");
  });

  test("una pestaña nueva parte del cursor compartido y avisa una vez de que debe recargar", () => {
    const cursor = createCursor(memoryStorage(), memoryStorage({ [KEY]: "20" }), "b1");
    expect(cursor.current()).toBe(20);
    expect(cursor.takeFreshStart()).toBe(true);
    expect(cursor.takeFreshStart()).toBe(false);
  });

  test("cada negocio tiene su propio cursor", () => {
    const tab = memoryStorage();
    const shared = memoryStorage();
    createCursor(tab, shared, "b1").advance(9);
    expect(createCursor(tab, shared, "b2").current()).toBeNull();
  });
});

describe("createCursor: reset", () => {
  test("reset baja el cursor de la pestaña y el compartido", () => {
    const tab = memoryStorage({ [KEY]: "500" });
    const shared = memoryStorage({ [KEY]: "500" });
    const cursor = createCursor(tab, shared, "b1");
    cursor.reset(10);
    expect(cursor.current()).toBe(10);
    expect([tab.data[KEY], shared.data[KEY]]).toEqual(["10", "10"]);
    expect(cursor.advance(11)).toBe(true);
    cursor.reset(Number.NaN);
    cursor.reset(-1);
    expect(cursor.current()).toBe(11);
  });
});
