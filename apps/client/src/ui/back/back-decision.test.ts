import { expect, test } from "bun:test";
import { backPlace, decideBack } from "./back-decision";

const base = { topModal: null, place: "other", canGoBack: true } as const;

test("con un modal abierto lo cierra, también en Inicio y en la entrada", () => {
  expect(decideBack({ ...base, topModal: "open" })).toBe("close-modal");
  expect(decideBack({ ...base, topModal: "open", place: "home" })).toBe("close-modal");
  expect(decideBack({ ...base, topModal: "open", place: "entry" })).toBe("close-modal");
});

test("con un modal guardando (cobro en curso) no hace nada", () => {
  expect(decideBack({ ...base, topModal: "busy", place: "home" })).toBe("ignore");
  expect(decideBack({ ...base, topModal: "busy", place: "entry" })).toBe("ignore");
});

test("en Inicio sin modales pide confirmar la salida; en la entrada sale", () => {
  expect(decideBack({ ...base, place: "home" })).toBe("confirm-exit");
  expect(decideBack({ ...base, place: "entry" })).toBe("exit");
});

test("en otra pantalla vuelve atrás o, sin historial, a Inicio", () => {
  expect(decideBack(base)).toBe("go-back");
  expect(decideBack({ ...base, canGoBack: false })).toBe("go-home");
});

test("clasifica las rutas con o sin barra final", () => {
  expect(backPlace("/")).toBe("home");
  expect(backPlace("/entrar/")).toBe("entry");
  expect(backPlace("/ventas")).toBe("other");
});
