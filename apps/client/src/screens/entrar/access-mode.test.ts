import { describe, expect, test } from "bun:test";
import { initialMode, linkCodeFromHash, reasonMessage } from "./access-mode";

describe("initialMode", () => {
  test("Android empieza por el código y el resto por entrar", () => {
    expect(initialMode("android", "")).toBe("codigo");
    expect(initialMode("windows", "")).toBe("entrar");
    expect(initialMode("web", "?next=/ventas")).toBe("entrar");
  });

  test("respeta ?modo= solo si es válido", () => {
    expect(initialMode("web", "?modo=activar")).toBe("activar");
    expect(initialMode("android", "?modo=otro")).toBe("codigo");
  });
});

describe("reasonMessage", () => {
  test("explica la desvinculación e ignora motivos desconocidos", () => {
    expect(reasonMessage("?motivo=desvinculado")).toContain("fue desvinculado");
    expect(reasonMessage("?motivo=<script>")).toBeNull();
    expect(reasonMessage("")).toBeNull();
  });
});

describe("linkCodeFromHash", () => {
  test("lee el código del fragmento", () => {
    expect(linkCodeFromHash("#c=AB12CD34")).toBe("AB12CD34");
    expect(linkCodeFromHash("#c=")).toBeNull();
    expect(linkCodeFromHash("")).toBeNull();
  });
});
