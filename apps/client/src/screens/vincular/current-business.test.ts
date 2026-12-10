import { describe, expect, test } from "bun:test";
import { welcomeMessage } from "../../ui/welcome";
import { currentBusinessNotice } from "./current-business";

describe("avisos de negocio al vincular", () => {
  test("antes de vincular nombra el negocio del que se va a salir", () => {
    const notice = currentBusinessNotice("Bodega La Esquina");
    expect(notice).toContain("«Bodega La Esquina»");
    expect(notice).toContain("sale de ese negocio");
  });

  test("al entrar dice a qué negocio se entró", () => {
    expect(welcomeMessage("Bodega del Atacante")).toBe("Entraste a «Bodega del Atacante»");
  });
});
