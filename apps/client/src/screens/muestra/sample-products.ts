export type SampleProduct = {
  code: string;
  name: string;
  priceUsdCents: number;
  stock: number;
};

export const SAMPLE_RATE = 888.891;

export const LOW_STOCK_THRESHOLD = 5;

/** Productos de ejemplo para la página de muestra del tema. */
export const SAMPLE_PRODUCTS: SampleProduct[] = [
  { code: "7591002000011", name: "Harina PAN 1 kg", priceUsdCents: 145, stock: 42 },
  { code: "7591016850012", name: "Arroz Mary 1 kg", priceUsdCents: 130, stock: 3 },
  { code: "7590011205158", name: "Café Fama de América 250 g", priceUsdCents: 410, stock: 0 },
  { code: "7591082000014", name: "Aceite Vatel 1 L", priceUsdCents: 385, stock: 18 },
];

export type StockLevel = "ok" | "low" | "out";

/** Nivel de stock para pintar la insignia. */
export function stockLevel(stock: number): StockLevel {
  if (stock <= 0) return "out";
  return stock <= LOW_STOCK_THRESHOLD ? "low" : "ok";
}
