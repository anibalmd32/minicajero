import { describe, expect, test } from "bun:test";
import { stockLevel } from "./sample-products";

describe("stockLevel", () => {
  test("distingue sin stock, stock bajo y normal", () => {
    expect(stockLevel(0)).toBe("out");
    expect(stockLevel(5)).toBe("low");
    expect(stockLevel(6)).toBe("ok");
  });
});
