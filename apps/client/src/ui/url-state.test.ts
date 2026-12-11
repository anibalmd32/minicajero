import { describe, expect, test } from "bun:test";
import { flagParam, urlWithParams } from "./url-state";

describe("urlWithParams", () => {
  test("pone y quita parámetros sin tocar los demás", () => {
    const href = "http://localhost/clientes?x=2&q=ana#lista";
    expect(urlWithParams(href, { q: "luis", deudores: true })).toBe("/clientes?x=2&q=luis&deudores=1#lista");
    expect(urlWithParams(href, { q: "", deudores: false })).toBe("/clientes?x=2#lista");
  });
});

describe("flagParam", () => {
  test("acepta 1 y true", () => {
    expect(flagParam(new URLSearchParams("a=1&b=TRUE&c=si"), "a")).toBe(true);
    expect(flagParam(new URLSearchParams("a=1&b=TRUE&c=si"), "b")).toBe(true);
    expect(flagParam(new URLSearchParams("a=1&b=TRUE&c=si"), "c")).toBe(false);
  });
});
