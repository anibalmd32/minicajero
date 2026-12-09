import { describe, expect, test } from "bun:test";
import { isApiErrorBody } from "./api-error";

describe("isApiErrorBody", () => {
  test("acepta el contrato de errores de la API", () => {
    expect(isApiErrorBody({ error: "Ya existe" })).toBe(true);
    expect(isApiErrorBody({ error: "Datos inválidos", details: { name: "Obligatorio" } })).toBe(true);
  });

  test("rechaza otras formas", () => {
    expect(isApiErrorBody(null)).toBe(false);
    expect(isApiErrorBody({ message: "x" })).toBe(false);
    expect(isApiErrorBody({ error: "x", details: { name: 3 } })).toBe(false);
  });
});
