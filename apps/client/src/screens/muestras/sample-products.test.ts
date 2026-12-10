import { describe, expect, test } from "bun:test";
import { sampleCatalog, stockLevel } from "./sample-products";

describe("stockLevel", () => {
  test("distingue sin stock, stock bajo y normal", () => {
    expect(stockLevel(0)).toBe("out");
    expect(stockLevel(5)).toBe("low");
    expect(stockLevel(6)).toBe("ok");
  });
});

describe("sampleCatalog", () => {
  test("genera códigos únicos", () => {
    const catalog = sampleCatalog(45);
    expect(catalog).toHaveLength(45);
    expect(new Set(catalog.map((product) => product.code)).size).toBe(45);
  });
});
