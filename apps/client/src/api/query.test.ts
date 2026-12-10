import { describe, expect, test } from "bun:test";
import { pathWithQuery } from "./query";

describe("pathWithQuery", () => {
  test("codifica los valores y omite los vacíos", () => {
    expect(pathWithQuery("/products", { q: "café & té", page: 2, only: true, a: "", b: null, c: undefined })).toBe(
      "/products?q=caf%C3%A9+%26+t%C3%A9&page=2&only=true",
    );
  });

  test("sin consulta deja la ruta igual", () => {
    expect(pathWithQuery("/health")).toBe("/health");
    expect(pathWithQuery("/health", { q: "" })).toBe("/health");
  });
});
