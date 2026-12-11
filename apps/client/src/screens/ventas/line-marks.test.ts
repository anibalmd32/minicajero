import { expect, test } from "bun:test";
import { addProduct, emptyCart, setQuantity, updateLineProduct } from "./cart";
import { arroz, firstLine } from "./cart/cart.test-support";
import { clearProductMarks, emptyMarks, lineHasError, lineMessage } from "./line-marks";

test("una línea por encima del stock nuevo se marca y no deja cobrar", () => {
  const cart = emptyCart();
  const marks = emptyMarks();
  addProduct(cart, arroz);
  setQuantity(cart, "2", 4);
  expect(lineHasError(marks, firstLine(cart))).toBe(false);
  updateLineProduct(cart, { ...arroz, stock: 1 });
  expect(lineHasError(marks, firstLine(cart))).toBe(true);
  expect(lineMessage(marks, firstLine(cart))).toEqual({
    text: "Solo queda 1 disponible: ajusta la cantidad.",
    tone: "error",
  });
});

test("el error escrito manda sobre el aviso, y el aviso solo advierte", () => {
  const cart = emptyCart();
  const marks = emptyMarks();
  addProduct(cart, arroz);
  marks.lineNotices.set("2", "El precio cambió");
  expect(lineMessage(marks, firstLine(cart))?.tone).toBe("warning");
  expect(lineHasError(marks, firstLine(cart))).toBe(false);
  marks.unavailable.set("2", "Este producto ya no existe: quítalo de la venta.");
  expect(lineMessage(marks, firstLine(cart))?.text).toContain("ya no existe");
  clearProductMarks(marks, "2");
  expect(lineMessage(marks, firstLine(cart))).toBeNull();
});
