import { describe, expect, test } from "bun:test";
import type { SettingsBody } from "../../api/settings";
import { fieldsToRefresh, SALES_FIELDS, settingsChange, settingsFieldText } from "./settings-values";

const settings: SettingsBody = {
  business_name: "Bodega",
  business_rif: "",
  business_address: "",
  business_phone: "",
  iva_percent: 12.75,
  display_currency: "USD",
  low_stock_threshold: 5,
};

describe("valores de la configuración", () => {
  test("muestra el IVA con coma decimal", () => {
    expect(settingsFieldText(settings, "iva_percent")).toBe("12,75");
    expect(settingsFieldText(settings, "low_stock_threshold")).toBe("5");
  });

  test("arma el cambio solo con los campos de la sección", () => {
    const values = { iva_percent: "16,5", display_currency: "VES", low_stock_threshold: "1.000", business_name: "X" };
    expect(settingsChange(values, SALES_FIELDS)).toEqual({
      iva_percent: 16.5,
      display_currency: "VES",
      low_stock_threshold: 1000,
    });
  });

  test("manda al servidor el texto que no se entendió", () => {
    expect(settingsChange({ iva_percent: "abc" }, ["iva_percent"])).toEqual({ iva_percent: "abc" });
  });

  test("no pisa los campos que el usuario está editando", () => {
    expect(fieldsToRefresh(["iva_percent", "business_name", "otro"], new Set(["iva_percent"]))).toEqual([
      "business_name",
    ]);
  });
});
