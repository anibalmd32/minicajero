import { ApiError } from "../../api/api-error";
import type { CartLine } from "./cart";

/** Qué hacer ante un rechazo del cobro. */
export type SaleConflict =
  | { kind: "stale"; changes: string[] }
  | { kind: "lines"; issues: Map<string, string> }
  | { kind: "customer"; message: string }
  | { kind: "no-rate"; message: string }
  | { kind: "other" };

const PRODUCT_DETAIL = /^products\.(.+)$/;
const ITEM_DETAIL = /^items\[(\d+)\]/;
const STALE_DETAIL = /^(prices\..+|rate|tax_percent)$/;

function productOf(field: string, lines: readonly CartLine[]): string | undefined {
  const product = PRODUCT_DETAIL.exec(field);
  if (product) return product[1];
  const item = ITEM_DETAIL.exec(field);
  return item ? lines[Number(item[1])]?.product_id : undefined;
}

function lineIssues(details: Record<string, string>, lines: readonly CartLine[]): Map<string, string> {
  const issues = new Map<string, string>();
  for (const [field, message] of Object.entries(details)) {
    const productId = productOf(field, lines);
    if (productId !== undefined) issues.set(productId, message);
  }
  return issues;
}

function isStale(error: ApiError): boolean {
  return error.status === 409 && Object.keys(error.details).some((field) => STALE_DETAIL.test(field));
}

/**
 * Clasifica el rechazo de `POST /invoices`: precios, tasa o IVA cambiados (`stale`), líneas con problema (stock,
 * producto desactivado o borrado), cliente inexistente, venta sin tasa o cualquier otro error.
 */
export function classifySaleError(error: unknown, lines: readonly CartLine[]): SaleConflict {
  if (!(error instanceof ApiError)) return { kind: "other" };
  if (isStale(error)) return { kind: "stale", changes: Object.values(error.details) };
  const issues = lineIssues(error.details, lines);
  if (issues.size > 0) return { kind: "lines", issues };
  const customer = error.details.customer_id;
  if (customer) return { kind: "customer", message: customer };
  if (error.status === 409 && /tasa/i.test(error.message)) return { kind: "no-rate", message: error.message };
  return { kind: "other" };
}
