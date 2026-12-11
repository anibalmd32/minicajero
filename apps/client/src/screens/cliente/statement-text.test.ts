import { expect, test } from "bun:test";
import type { CustomerStatement, StatementEntry } from "../../api/payments";
import { canRevert, entriesCountText, entryDetail, pendingCountText } from "./statement-text";

const base = {
  kind: "invoice",
  invoice_status: "pending",
  payment_type: "credit",
  currency: null,
  rate: 36.5,
  payment_id: null,
  counts: true,
} as StatementEntry;

test("detalle de cada movimiento como 1.x", () => {
  expect(entryDetail(base)).toBe("Fiado");
  expect(entryDetail({ ...base, payment_type: "cash" })).toBe("Contado: pagada al vender");
  expect(entryDetail({ ...base, invoice_status: "void" })).toBe("Anulada: no suma al saldo");
  expect(entryDetail({ ...base, kind: "payment", currency: "VES" })).toBe("Recibido en bolívares · Tasa Bs 36,50");
});

test("solo se revierte un abono que cuenta", () => {
  expect(canRevert({ ...base, kind: "payment", payment_id: "p" })).toBe(true);
  expect(canRevert({ ...base, kind: "payment", payment_id: "p", counts: false })).toBe(false);
  expect(canRevert(base)).toBe(false);
});

test("textos de cuentas", () => {
  const summary = { pending_invoices: 2, oldest_pending_at: "2026-12-01" } as CustomerStatement["summary"];
  expect(pendingCountText(summary, () => "1 dic")).toBe("2 desde el 1 dic");
  expect(entriesCountText(1)).toBe("1 movimiento");
});
