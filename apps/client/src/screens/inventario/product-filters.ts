import type { ProductBody, ProductFlags } from "../../api/products";
import { unitsLabel } from "../../ui/number-input";

/** Filtro de estado del inventario. */
export type ProductFilter = "all" | "low" | "out" | "inactive";

/** Búsqueda y filtro del listado. */
export type ProductFilters = { q: string; filter: ProductFilter };

/** Textos del listado vacío y qué hace su botón. */
export type ProductEmptyState = { title: string; text: string; action: string; does: "create" | "clear" | "show-all" };

/** Parámetros de la URL, como 1.x: `?q=` y `?filtro=bajo|agotados|inactivos`. */
export const SEARCH_PARAM = "q";
export const FILTER_PARAM = "filtro";

const FILTER_SLUGS: Record<ProductFilter, string> = { all: "", low: "bajo", out: "agotados", inactive: "inactivos" };

const FILTER_FLAGS: Record<ProductFilter, ProductFlags> = {
  all: {},
  low: { active: true, low_stock: true },
  out: { active: true, out_of_stock: true },
  inactive: { active: false },
};

const FILTER_NOUNS: Record<ProductFilter, string> = {
  all: "",
  low: " con stock bajo",
  out: " sin stock",
  inactive: " inactivos",
};

/** Lee un filtro desde su valor en la URL o en el control. */
export function parseFilter(value: string): ProductFilter {
  const match = (Object.keys(FILTER_SLUGS) as ProductFilter[]).find(
    (filter) => filter === value || (FILTER_SLUGS[filter] !== "" && FILTER_SLUGS[filter] === value),
  );
  return match ?? "all";
}

/** Lee búsqueda y filtro de la consulta de la URL. */
export function filtersFromSearch(search: string): ProductFilters {
  const params = new URLSearchParams(search);
  return {
    q: params.get(SEARCH_PARAM)?.trim() ?? "",
    filter: parseFilter(params.get(FILTER_PARAM)?.trim().toLowerCase() ?? ""),
  };
}

/** Valor del filtro en la URL (vacío para «Todos»). */
export function filterSlug(filter: ProductFilter): string {
  return FILTER_SLUGS[filter];
}

/** Banderas de la API para el filtro. «Stock bajo» y «Sin stock» solo miran productos activos. */
export function filterFlags(filter: ProductFilter): ProductFlags {
  return FILTER_FLAGS[filter];
}

/** Indica si un producto cumple el filtro, con el umbral del negocio. */
export function matchesFilter(
  product: Pick<ProductBody, "active" | "stock">,
  filter: ProductFilter,
  threshold: number,
) {
  if (filter === "inactive") return !product.active;
  if (filter === "low") return product.active && product.stock <= threshold;
  if (filter === "out") return product.active && product.stock === 0;
  return true;
}

/** Texto de la regla de stock bajo: «5 unidades o menos». */
export function lowStockRule(threshold: number): string {
  return `${unitsLabel(threshold)} o menos`;
}

const FILTER_EMPTY: Record<Exclude<ProductFilter, "all">, (threshold: number) => { title: string; text: string }> = {
  low: (threshold) => ({
    title: "Nada con stock bajo",
    text: `Ningún producto activo tiene ${lowStockRule(threshold)}. El inventario está bien surtido.`,
  }),
  out: () => ({ title: "Nada agotado", text: "Todos los productos activos tienen existencias." }),
  inactive: () => ({ title: "No hay productos inactivos", text: "Los productos que desactives aparecen aquí." }),
};

/** Mensaje del listado vacío según la búsqueda y el filtro. */
export function productEmptyState(filters: ProductFilters, threshold: number): ProductEmptyState {
  if (filters.q !== "") {
    const text = `No hay productos${FILTER_NOUNS[filters.filter]} que coincidan con «${filters.q}». Prueba con otro código o nombre.`;
    return { title: "Ningún producto coincide", text, action: "Quitar filtros", does: "clear" };
  }
  if (filters.filter !== "all") {
    return { ...FILTER_EMPTY[filters.filter](threshold), action: "Ver todos los productos", does: "show-all" };
  }
  return {
    title: "Aún no hay productos",
    text: "Registra tus productos con su precio en dólares y su stock para empezar a vender.",
    action: "Registrar el primer producto",
    does: "create",
  };
}
