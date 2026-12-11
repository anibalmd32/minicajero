import { api } from "./api";
import type { ProductBody } from "./generated/ProductBody";
import type { ProductPage } from "./generated/ProductPage";
import type { StockMovementPage } from "./generated/StockMovementPage";

export type { EntityChangedPayload } from "./generated/EntityChangedPayload";
export type { ProductBody } from "./generated/ProductBody";
export type { ProductPage } from "./generated/ProductPage";
export type { StockMovedPayload } from "./generated/StockMovedPayload";
export type { StockMovementBody } from "./generated/StockMovementBody";
export type { StockMovementPage } from "./generated/StockMovementPage";

/** Filtros del listado según el servidor: activos, stock bajo y sin stock. */
export type ProductFlags = { active?: boolean; low_stock?: boolean; out_of_stock?: boolean };

/** Criterios del listado. */
export type ProductSearch = ProductFlags & { q: string; limit: number; offset: number };

/** Datos de un producto para guardar. `stock` solo en el alta; el precio va en USD. */
export type ProductInput = {
  code: string;
  name: string;
  price_usd: number | string | null;
  active: boolean;
  stock?: number | string | null;
};

/** Ajuste de stock: sumar o restar (`delta`) o fijar (`set`), con motivo opcional. */
export type StockAdjustment = { delta: number; reason: string } | { set: number; reason: string };

const productPath = (id: string) => `/products/${encodeURIComponent(id)}`;

/** Busca productos con el umbral de stock bajo del negocio. */
export function listProducts(search: ProductSearch): Promise<ProductPage> {
  return api.get<ProductPage>("/products", { ...search });
}

/** Un producto. */
export function getProduct(id: string): Promise<ProductBody> {
  return api.get<ProductBody>(productPath(id));
}

/** Producto con ese código exacto. 404 si no existe. */
export function getProductByCode(code: string): Promise<ProductBody> {
  return api.get<ProductBody>("/products/by-code", { code });
}

/** Registra un producto. */
export function createProduct(input: ProductInput): Promise<ProductBody> {
  return api.post<ProductBody>("/products", input);
}

/** Cambia código, nombre, precio y estado de un producto. */
export function updateProduct(id: string, input: ProductInput): Promise<ProductBody> {
  return api.put<ProductBody>(productPath(id), input);
}

/** Elimina un producto. 409 si tiene ventas o movimientos. */
export function deleteProduct(id: string): Promise<void> {
  return api.delete(productPath(id));
}

/** Ajusta el stock y lo anota en el historial. */
export function adjustStock(id: string, adjustment: StockAdjustment): Promise<ProductBody> {
  return api.patch<ProductBody>(`${productPath(id)}/stock`, adjustment);
}

/** Historial de stock de un producto, del más reciente al más antiguo. */
export function productMovements(id: string, limit: number, offset: number): Promise<StockMovementPage> {
  return api.get<StockMovementPage>(`${productPath(id)}/stock-movements`, { limit, offset });
}
