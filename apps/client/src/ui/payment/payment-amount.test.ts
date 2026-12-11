import { expect, test } from "bun:test";
import { AMBIGUOUS_AMOUNT, amountError, enteredAmountCents } from "./payment-amount";

test("1.050 se rechaza con su explicación; 1.050,00 y 1050 se entienden", () => {
  expect(amountError("1.050")).toBe(AMBIGUOUS_AMOUNT);
  expect(enteredAmountCents("1.050")).toBeNull();
  expect(enteredAmountCents("1.050,00")).toBe(105000);
  expect(enteredAmountCents("1050")).toBe(105000);
  expect(enteredAmountCents("10,5")).toBe(1050);
});

test("vacío, cero o texto no son montos", () => {
  expect(amountError(" ")).toBe("Escribe el monto del abono.");
  expect(enteredAmountCents("0")).toBeNull();
  expect(enteredAmountCents("abc")).toBeNull();
});
