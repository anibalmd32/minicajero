import { describe, expect, test } from "bun:test";
import { ApiError, errorMessage, isApiErrorBody, isServerUnreachable, networkError, toApiError } from "./api-error";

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

describe("toApiError", () => {
  test("usa el mensaje y los detalles del servidor", () => {
    const error = toApiError(400, { error: "Revisa los datos", details: { email: "Correo no válido" } });
    expect(error.status).toBe(400);
    expect(error.message).toBe("Revisa los datos");
    expect(error.details).toEqual({ email: "Correo no válido" });
    expect(error.hasFieldErrors).toBe(true);
  });

  test("sin cuerpo válido usa un mensaje por estado", () => {
    expect(toApiError(404, "texto").message).toBe("No encontramos lo que buscas");
    expect(toApiError(418, undefined).message).toBe("Error inesperado (418)");
    expect(toApiError(500, { error: "" }).hasFieldErrors).toBe(false);
  });
});

describe("isServerUnreachable", () => {
  test("detecta que el servidor no está al alcance", () => {
    expect(isServerUnreachable(networkError())).toBe(true);
    expect(isServerUnreachable(new ApiError(502, "x"))).toBe(true);
    expect(isServerUnreachable(new ApiError(503, "x"))).toBe(true);
    expect(isServerUnreachable(new ApiError(504, "x"))).toBe(true);
  });

  test("no confunde otros errores con la falta de conexión", () => {
    for (const status of [400, 401, 403, 404, 409, 429, 500]) {
      expect(isServerUnreachable(new ApiError(status, "x"))).toBe(false);
    }
    expect(isServerUnreachable(new Error("otro"))).toBe(false);
    expect(isServerUnreachable("texto")).toBe(false);
  });
});

describe("errorMessage", () => {
  test("muestra el mensaje del servidor o uno genérico", () => {
    expect(errorMessage(new ApiError(409, "La factura ya está anulada"))).toBe("La factura ya está anulada");
    expect(errorMessage(new Error("detalle interno"))).toBe("Algo salió mal. Inténtalo de nuevo");
  });
});
