import { describe, expect, test } from "bun:test";
import { balanceChangeAction, customerChangeAction, editNotice, type VisibleCustomers } from "./customer-live";

const visible = (debtorsOnly = false): VisibleCustomers => ({ ids: new Set(["a", "b"]), debtorsOnly });

describe("customer.changed", () => {
  test("una fila visible editada se vuelve a leer sola", () => {
    expect(customerChangeAction({ id: "a", action: "updated" }, visible())).toEqual({ kind: "refresh-row", id: "a" });
  });

  test("altas, bajas y cambios fuera de la página recargan la página visible", () => {
    expect(customerChangeAction({ id: "z", action: "created" }, visible())).toEqual({ kind: "reload" });
    expect(customerChangeAction({ id: "a", action: "deleted" }, visible())).toEqual({ kind: "reload" });
    expect(customerChangeAction({ id: "z", action: "updated" }, visible())).toEqual({ kind: "reload" });
  });
});

describe("saldo por facturas y abonos", () => {
  test("cambia solo el saldo de la fila visible", () => {
    expect(balanceChangeAction("a", 500, visible())).toEqual({ kind: "set-balance", id: "a", balanceUsdCents: 500 });
  });

  test("ignora ventas sin cliente y clientes fuera de la página", () => {
    expect(balanceChangeAction(null, null, visible())).toEqual({ kind: "none" });
    expect(balanceChangeAction("z", 500, visible())).toEqual({ kind: "none" });
  });

  test("con solo deudores, quien queda al día sale y quien pasa a deber entra", () => {
    expect(balanceChangeAction("a", 0, visible(true))).toEqual({ kind: "reload" });
    expect(balanceChangeAction("z", 100, visible(true))).toEqual({ kind: "reload" });
    expect(balanceChangeAction("a", 100, visible(true))).toEqual({
      kind: "set-balance",
      id: "a",
      balanceUsdCents: 100,
    });
    expect(balanceChangeAction("z", 0, visible(true))).toEqual({ kind: "none" });
  });

  test("es idempotente: el mismo evento dos veces da la misma acción", () => {
    const first = balanceChangeAction("a", 700, visible());
    expect(balanceChangeAction("a", 700, visible())).toEqual(first);
  });
});

describe("aviso del modal de edición", () => {
  test("solo avisa del cliente que se edita", () => {
    expect(editNotice({ id: "a", action: "updated" }, "b")).toBeNull();
    expect(editNotice({ id: "a", action: "updated" }, null)).toBeNull();
    expect(editNotice({ id: "a", action: "updated" }, "a")).toContain("si guardas, quedan tus datos");
    expect(editNotice({ id: "a", action: "deleted" }, "a")).toContain("Ya no se puede guardar");
  });
});
