import { expect, test } from "bun:test";
import { readIdParam } from "./url-id";

test("lee un UUID de la consulta", () => {
  expect(readIdParam("?id=01A26697-F87F-77B2-8B01-454C93BD1C78")).toBe("01a26697-f87f-77b2-8b01-454c93bd1c78");
});

test("rechaza lo que no es un UUID", () => {
  expect(readIdParam("")).toBeNull();
  expect(readIdParam("?id=12")).toBeNull();
  expect(readIdParam("?id=../facturas")).toBeNull();
});
