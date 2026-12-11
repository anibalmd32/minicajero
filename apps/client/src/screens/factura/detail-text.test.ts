import { expect, test } from "bun:test";
import type { InvoiceDetailBody, InvoiceItemBody } from "../../api/invoices";
import { canPay, paymentDetail, voidNoticeText, voidStockText } from "./detail-text";

const item = (quantity: number) => ({ quantity }) as InvoiceItemBody;

test("la anulación dice cuánto vuelve al inventario", () => {
  expect(voidStockText({ items: [item(2), item(1)] })).toBe("Se devolverán al inventario 3 unidades (2 productos).");
  expect(voidStockText({ items: [item(1)] })).toBe("Se devolverán al inventario 1 unidad (1 producto).");
});

test("aviso de anulada con motivo o sin él", () => {
  expect(voidNoticeText({ voided_at: null, void_reason: "error de cantidad" })).toContain("Motivo: error de cantidad.");
  expect(voidNoticeText({ voided_at: null, void_reason: null })).toContain("Sin motivo indicado.");
});

test("solo se abona a una fiada con saldo", () => {
  const base = { payment_type: "credit", status: "pending", balance_usd_cents: 100 } as InvoiceDetailBody;
  expect(canPay(base)).toBe(true);
  expect(canPay({ ...base, status: "void" })).toBe(false);
  expect(canPay({ ...base, payment_type: "cash" })).toBe(false);
  expect(paymentDetail({ currency: "VES", rate: 40 })).toBe("En bolívares · Tasa Bs 40,00");
});
