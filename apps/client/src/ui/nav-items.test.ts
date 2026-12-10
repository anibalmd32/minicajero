import { describe, expect, test } from "bun:test";
import { isCurrentSection, isInMoreMenu, MAIN_NAV } from "./nav-items";

describe("isCurrentSection", () => {
  test("marca la sección y sus subpáginas", () => {
    expect(isCurrentSection("/clientes", "/clientes")).toBe(true);
    expect(isCurrentSection("/clientes", "/clientes/estado/")).toBe(true);
    expect(isCurrentSection("/clientes", "/clientesx")).toBe(false);
  });

  test("el inicio solo se marca en la raíz", () => {
    expect(isCurrentSection("/", "/")).toBe(true);
    expect(isCurrentSection("/", "/ventas")).toBe(false);
  });
});

describe("navegación", () => {
  test("el dock tiene cuatro secciones más «Más»", () => {
    expect(MAIN_NAV.map((item) => item.label)).toEqual(["Inicio", "Ventas", "Inventario", "Clientes"]);
    expect(isInMoreMenu("/configuracion")).toBe(true);
    expect(isInMoreMenu("/ventas")).toBe(false);
  });
});
