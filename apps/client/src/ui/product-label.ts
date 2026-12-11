import type { ProductBody } from "../api/generated/ProductBody";

/** Nombre con código: `Arroz 1 kg (ARZ-1)`. */
export function productLabel(product: Pick<ProductBody, "code" | "name">): string {
  return product.code ? `${product.name} (${product.code})` : product.name;
}
