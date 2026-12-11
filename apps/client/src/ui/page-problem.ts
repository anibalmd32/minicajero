import { ApiError, errorMessage } from "../api/api-error";
import type { PageProblem } from "./page-state";

/** Qué se busca en la página: «este cliente», «esta factura». */
export type Subject = { missingTitle: string; missingText: string; failedTitle: string };

/** Problema para un identificador que no es un UUID: no hay nada que reintentar. */
export function invalidIdProblem(subject: Subject): PageProblem {
  return { title: subject.missingTitle, text: subject.missingText, canRetry: false };
}

/** Problema al cargar: 404 (no existe, sin reintento) o cualquier otro fallo (con reintento). */
export function loadProblem(subject: Subject, error: unknown): PageProblem {
  if (error instanceof ApiError && error.status === 404) return invalidIdProblem(subject);
  return { title: subject.failedTitle, text: errorMessage(error), canRetry: true };
}
