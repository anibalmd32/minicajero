import { describe, expect, test } from "bun:test";
import { LOGIN_PATH, loginDestination, loginUrl, safeNextPath } from "./login-url";

describe("safeNextPath", () => {
  test("acepta rutas internas con consulta y fragmento", () => {
    expect(safeNextPath("/ventas")).toBe("/ventas");
    expect(safeNextPath("/clientes?solo=deudores#lista")).toBe("/clientes?solo=deudores#lista");
  });

  test("rechaza destinos externos o raros", () => {
    const unsafe = [
      null,
      "",
      "ventas",
      "//evil.example",
      "///evil.example",
      "/\\evil.example",
      "\\\\evil.example",
      "https://evil.example",
      "javascript:alert(1)",
      "/ventas\nSet-Cookie: x",
      "/ventas\r",
      "/ventas\t",
      "/ventas\u0000",
    ];
    for (const value of unsafe) expect(safeNextPath(value)).toBeNull();
  });

  test("no vuelve a la página de acceso", () => {
    expect(safeNextPath(LOGIN_PATH)).toBeNull();
    expect(safeNextPath("/entrar/?next=/x")).toBeNull();
  });
});

describe("loginDestination", () => {
  test("usa next si es seguro y si no el inicio", () => {
    expect(loginDestination("?next=%2Ffacturas%3Fpagina%3D2")).toBe("/facturas?pagina=2");
    expect(loginDestination("?next=https%3A%2F%2Fevil.example")).toBe("/");
    expect(loginDestination("?next=%2F%2Fevil.example")).toBe("/");
    expect(loginDestination("")).toBe("/");
  });
});

describe("loginUrl", () => {
  test("recuerda la página pedida", () => {
    expect(loginUrl("/ventas", "?q=cafe")).toBe("/entrar?next=%2Fventas%3Fq%3Dcafe");
  });

  test("desde el inicio o la propia página no añade next", () => {
    expect(loginUrl("/", "")).toBe(LOGIN_PATH);
    expect(loginUrl("/entrar", "?next=/x")).toBe(LOGIN_PATH);
  });

  test("añade el motivo", () => {
    expect(loginUrl("/", "", "desvinculado")).toBe("/entrar?motivo=desvinculado");
  });
});
