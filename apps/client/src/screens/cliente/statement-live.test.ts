import { expect, test } from "bun:test";
import type { PayloadOf } from "../../realtime/bus";
import { touchesCustomer } from "./statement-live";

const payment = (customer_id: string | null) => ({ customer_id }) as PayloadOf<"payment.created">;

test("un abono o una factura de este cliente tocan su estado de cuenta", () => {
  expect(touchesCustomer("payment.created", payment("c1"), "c1")).toBe(true);
  expect(touchesCustomer("invoice.voided", { customer_id: "c1" } as PayloadOf<"invoice.voided">, "c1")).toBe(true);
});

test("lo de otro cliente o de consumidor final no", () => {
  expect(touchesCustomer("payment.deleted", payment("c2"), "c1")).toBe(false);
  expect(touchesCustomer("invoice.created", { customer_id: null } as PayloadOf<"invoice.created">, "c1")).toBe(false);
  expect(touchesCustomer("customer.changed", { id: "c2", action: "updated" }, "c1")).toBe(false);
});
