import { expect, test } from "bun:test";
import { invoiceShareText, statementShareText } from "./share-text";

const invoice = {
  business: "Bodega La Esquina",
  number: 12,
  date: "11/12/2026",
  voided: false,
  totalUsdCents: 1050,
  totalBsCents: 248280,
  balanceUsdCents: 0,
  balanceBsCents: 0,
};

test("factura pagada: negocio, número, fecha y total en dos monedas", () => {
  expect(invoiceShareText(invoice)).toBe(
    "Bodega La Esquina\nFactura #12 · 11/12/2026\nTotal: $ 10,50 (Bs 2.482,80)\nPagada",
  );
});

test("factura fiada con saldo: el saldo a la tasa de hoy", () => {
  const text = invoiceShareText({ ...invoice, balanceUsdCents: 300, balanceBsCents: 70937 });
  expect(text.split("\n").at(-1)).toBe("Saldo: $ 3,00 (Bs 709,37 a la tasa de hoy)");
  expect(
    invoiceShareText({ ...invoice, balanceUsdCents: 300, balanceBsCents: null })
      .split("\n")
      .at(-1),
  ).toBe("Saldo: $ 3,00");
});

test("factura anulada lo dice en vez del saldo", () => {
  expect(
    invoiceShareText({ ...invoice, voided: true, balanceUsdCents: 300 })
      .split("\n")
      .at(-1),
  ).toBe("Anulada");
});

const statement = {
  business: "Bodega La Esquina",
  customer: "Pedro Ramírez",
  date: "11/12/2026",
  balanceUsdCents: 675,
  balanceBsCents: 159609,
  pendingInvoices: 1,
};

test("estado de cuenta con deuda: saldo y facturas pendientes", () => {
  expect(statementShareText(statement)).toBe(
    "Bodega La Esquina\nEstado de cuenta de Pedro Ramírez · 11/12/2026\nSaldo pendiente: $ 6,75 (Bs 1.596,09 a la tasa de hoy)\n1 factura pendiente",
  );
  expect(statementShareText({ ...statement, pendingInvoices: 3 })).toContain("3 facturas pendientes");
});

test("estado de cuenta al día", () => {
  expect(
    statementShareText({ ...statement, balanceUsdCents: 0 })
      .split("\n")
      .at(-1),
  ).toBe("Al día: no tiene deuda pendiente.");
});
