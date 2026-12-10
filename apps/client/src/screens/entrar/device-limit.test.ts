import { describe, expect, test } from "bun:test";
import { ApiError } from "../../api/api-error";
import { accessErrorMessage } from "./device-limit";

describe("accessErrorMessage", () => {
  test("al llegar al límite explica cómo liberar un cupo", () => {
    const error = new ApiError(409, "Ya hay 5 dispositivos vinculados. Revoca uno para vincular otro");
    expect(accessErrorMessage(error)).toContain("desvincula uno en Configuración, Dispositivos");
  });

  test("los demás errores muestran el mensaje del servidor", () => {
    expect(accessErrorMessage(new ApiError(409, "El código ya se usó"))).toBe("El código ya se usó");
    expect(accessErrorMessage(new ApiError(401, "Correo o contraseña incorrectos"))).toBe(
      "Correo o contraseña incorrectos",
    );
  });
});
