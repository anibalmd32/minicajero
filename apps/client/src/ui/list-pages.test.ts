import { describe, expect, test } from "bun:test";
import { lastPageOffset, nextOffset, pageCountLabel, previousOffset } from "./list-pages";

const noun = { one: "cliente", other: "clientes" };
const page = (offset: number, count: number, total: number) => ({
  items: Array.from({ length: count }, (_, index) => index),
  total,
  limit: 20,
  offset,
});

describe("pageCountLabel", () => {
  test("cuenta todo si cabe en una página", () => {
    expect(pageCountLabel(page(0, 1, 1), noun)).toBe("1 cliente");
    expect(pageCountLabel(page(0, 12, 12), noun)).toBe("12 clientes");
  });

  test("muestra el tramo si hay más páginas", () => {
    expect(pageCountLabel(page(20, 20, 1057), noun)).toBe("21–40 de 1.057 clientes");
  });
});

describe("paginación", () => {
  test("calcula la página anterior y la siguiente", () => {
    expect(previousOffset(page(0, 20, 57))).toBeNull();
    expect(previousOffset(page(20, 20, 57))).toBe(0);
    expect(nextOffset(page(20, 20, 57))).toBe(40);
    expect(nextOffset(page(40, 17, 57))).toBeNull();
  });

  test("vuelve a la última página con elementos", () => {
    expect(lastPageOffset(40, 20)).toBe(20);
    expect(lastPageOffset(41, 20)).toBe(40);
    expect(lastPageOffset(0, 20)).toBe(0);
  });
});
