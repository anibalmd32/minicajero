import { type CartLine, stockIssue } from "./cart";

/** Avisos por producto que se pintan en las líneas del carrito. */
export type LineMarks = {
  unavailable: Map<string, string>;
  serverIssues: Map<string, string>;
  lineNotices: Map<string, string>;
  inputErrors: Map<string, string>;
};

/** Tono del aviso de una línea. */
export type LineTone = "error" | "warning";

/** Avisos vacíos. */
export function emptyMarks(): LineMarks {
  return { unavailable: new Map(), serverIssues: new Map(), lineNotices: new Map(), inputErrors: new Map() };
}

/** Quita los avisos de un producto. */
export function clearProductMarks(marks: LineMarks, productId: string): void {
  for (const map of Object.values(marks)) map.delete(productId);
}

/** Quita todos los avisos. */
export function clearAllMarks(marks: LineMarks): void {
  for (const map of Object.values(marks)) map.clear();
}

/** La línea no deja cobrar: producto no disponible, rechazo del servidor o más unidades que el stock. */
export function lineHasError(marks: LineMarks, line: CartLine): boolean {
  const id = line.product_id;
  return marks.unavailable.has(id) || marks.serverIssues.has(id) || stockIssue(line) !== null;
}

/** Aviso que se muestra bajo la línea, con su tono, o `null`. */
export function lineMessage(marks: LineMarks, line: CartLine): { text: string; tone: LineTone } | null {
  const id = line.product_id;
  const error =
    marks.inputErrors.get(id) ?? marks.unavailable.get(id) ?? marks.serverIssues.get(id) ?? stockIssue(line);
  if (error) return { text: error, tone: "error" };
  const notice = marks.lineNotices.get(id);
  return notice ? { text: notice, tone: "warning" } : null;
}
