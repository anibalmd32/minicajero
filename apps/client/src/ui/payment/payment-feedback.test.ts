import { expect, test } from "bun:test";
import type { CustomerPaymentResult } from "../../api/payments";
import { customerPaymentSummary } from "./payment-feedback";

function result(balance: number, settled: number[], partial: number[]): CustomerPaymentResult {
  const payment = (invoice_number: number, invoice_settled: boolean) =>
    ({ invoice_number, invoice_settled }) as CustomerPaymentResult["payments"][number];
  return {
    customer: { balance_usd_cents: balance } as CustomerPaymentResult["customer"],
    amount_usd_cents: 800,
    amount_bs_cents: 29200,
    currency: "USD",
    rate: 36.5,
    payments: [...settled.map((n) => payment(n, true)), ...partial.map((n) => payment(n, false))],
  };
}

test("dice qué facturas quedaron pagadas y cuánto queda", () => {
  expect(customerPaymentSummary(result(900, [3], [5]), 36.5)).toBe(
    "Abono de $ 8,00 (Bs 292,00) registrado. Quedó pagada la factura #3. Abono parcial a la factura #5. Saldo pendiente: $ 9,00 (Bs 328,50).",
  );
});

test("cliente al día", () => {
  expect(customerPaymentSummary(result(0, [3, 5], []), 36.5)).toContain(
    "Quedaron pagadas las facturas #3, #5. El cliente quedó al día.",
  );
});
