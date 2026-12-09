import { describe, expect, test } from "bun:test";
import { apiBaseUrl, apiUrl } from "./api-url";

describe("apiBaseUrl", () => {
  test("quita espacios y barras finales", () => {
    expect(apiBaseUrl(" https://api.ejemplo.com/ ")).toBe("https://api.ejemplo.com");
  });

  test("sin variable usa el mismo origen", () => {
    expect(apiBaseUrl(undefined)).toBe("");
  });
});

describe("apiUrl", () => {
  test("une la base con /api/v1 y la ruta", () => {
    expect(apiUrl("/health", "http://127.0.0.1:4100")).toBe("http://127.0.0.1:4100/api/v1/health");
    expect(apiUrl("health", "")).toBe("/api/v1/health");
  });
});
