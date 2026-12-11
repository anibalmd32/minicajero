/** Enlace de la navegación principal. */
export type NavItem = { href: string; label: string; icon: NavIcon };

/** Iconos disponibles para la navegación. */
export type NavIcon =
  | "inicio"
  | "ventas"
  | "inventario"
  | "clientes"
  | "facturas"
  | "movimientos"
  | "configuracion"
  | "mas";

/** Secciones fijas en el `dock` del móvil y en la barra de escritorio. */
export const MAIN_NAV: readonly NavItem[] = [
  { href: "/", label: "Inicio", icon: "inicio" },
  { href: "/ventas", label: "Ventas", icon: "ventas" },
  { href: "/inventario", label: "Inventario", icon: "inventario" },
  { href: "/clientes", label: "Clientes", icon: "clientes" },
];

/** Secciones del menú «Más». En escritorio van también en la barra. */
export const MORE_NAV: readonly NavItem[] = [
  { href: "/facturas", label: "Facturas", icon: "facturas" },
  { href: "/movimientos", label: "Movimientos", icon: "movimientos" },
  { href: "/configuracion", label: "Configuración", icon: "configuracion" },
];

function normalize(path: string): string {
  const trimmed = path.replace(/\/+$/, "");
  return trimmed === "" ? "/" : trimmed;
}

/** Indica si la ruta actual pertenece a la sección del enlace. */
export function isCurrentSection(href: string, pathname: string): boolean {
  const section = normalize(href);
  const current = normalize(pathname);
  return section === current || (section !== "/" && current.startsWith(`${section}/`));
}

/** Indica si la ruta actual está dentro del menú «Más». */
export function isInMoreMenu(pathname: string): boolean {
  return MORE_NAV.some((item) => isCurrentSection(item.href, pathname));
}
