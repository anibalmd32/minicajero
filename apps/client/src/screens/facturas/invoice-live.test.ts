import { expect, test } from "bun:test";
import type { PayloadOf } from "../../realtime/bus";
import { invoiceChangeAction, paymentChangeAction } from "./invoice-live";

const visible = new Set(["f1"]);

test("una anulación en otro dispositivo cambia la fila al momento y recarga los totales", () => {
  const voided = { id: "f1", status: "void", balance_usd_cents: 0 } as PayloadOf<"invoice.voided">;
  expect(invoiceChangeAction(voided, visible)).toEqual({
    patch: { id: "f1", status: "void", balanceUsdCents: 0 },
    reload: true,
  });
});

test("una factura fuera de la página solo recarga", () => {
  const created = { id: "f9", status: "paid", balance_usd_cents: 0 } as PayloadOf<"invoice.created">;
  expect(invoiceChangeAction(created, visible)).toEqual({ patch: null, reload: true });
});

test("un abono cambia el saldo de su factura con el valor del evento", () => {
  const paid = {
    invoice_id: "f1",
    invoice_status: "paid",
    invoice_balance_usd_cents: 0,
  } as PayloadOf<"payment.created">;
  expect(paymentChangeAction(paid, visible).patch).toEqual({ id: "f1", status: "paid", balanceUsdCents: 0 });
  expect(paymentChangeAction(paid, visible)).toEqual(paymentChangeAction(paid, visible));
});
