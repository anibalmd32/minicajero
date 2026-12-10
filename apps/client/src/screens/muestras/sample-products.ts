export type SampleProduct = {
  code: string;
  name: string;
  priceUsdCents: number;
  stock: number;
};

export const SAMPLE_RATE = 888.891;

export const LOW_STOCK_THRESHOLD = 5;

/** Productos de ejemplo para la página de muestras. */
export const SAMPLE_PRODUCTS: SampleProduct[] = [
  { code: "7591002000011", name: "Harina PAN 1 kg", priceUsdCents: 145, stock: 42 },
  { code: "7591016850012", name: "Arroz Mary 1 kg", priceUsdCents: 130, stock: 3 },
  { code: "7590011205158", name: "Café Fama de América 250 g", priceUsdCents: 410, stock: 0 },
  { code: "7591082000014", name: "Aceite Vatel 1 L", priceUsdCents: 385, stock: 18 },
];

/** Catálogo de ejemplo de `count` productos para probar la paginación. */
export function sampleCatalog(count: number): SampleProduct[] {
  return Array.from({ length: count }, (_, index) => {
    const base = SAMPLE_PRODUCTS[index % SAMPLE_PRODUCTS.length] ?? SAMPLE_PRODUCTS[0];
    return {
      code: String(7590000000000 + index),
      name: `${base?.name ?? "Producto"} · lote ${index + 1}`,
      priceUsdCents: (base?.priceUsdCents ?? 100) + index,
      stock: (index * 7) % 30,
    };
  });
}

export type StockLevel = "ok" | "low" | "out";

/** Nivel de stock para pintar la insignia. */
export function stockLevel(stock: number): StockLevel {
  if (stock <= 0) return "out";
  return stock <= LOW_STOCK_THRESHOLD ? "low" : "ok";
}

/** Clases de la insignia de stock según su nivel. */
export const STOCK_BADGE_CLASS: Record<StockLevel, string> = {
  ok: "badge badge-ghost",
  low: "badge border-warning/40 bg-warning/15 font-bold text-amber-text",
  out: "badge badge-error badge-soft font-bold",
};
