import { expect, test } from "bun:test";
import { ApiError } from "../api/api-error";
import { invalidIdProblem, loadProblem } from "./page-problem";

const subject = { missingTitle: "No existe", missingText: "Vuelve a la lista", failedTitle: "No se pudo cargar" };

test("un id inválido o inexistente no ofrece reintentar", () => {
  expect(invalidIdProblem(subject).canRetry).toBe(false);
  expect(loadProblem(subject, new ApiError(404, "x"))).toEqual({
    title: "No existe",
    text: "Vuelve a la lista",
    canRetry: false,
  });
});

test("un fallo de conexión ofrece reintentar con el mensaje", () => {
  expect(loadProblem(subject, new ApiError(0, "No hay conexión con MiniCajero"))).toEqual({
    title: "No se pudo cargar",
    text: "No hay conexión con MiniCajero",
    canRetry: true,
  });
});
