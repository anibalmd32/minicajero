/** Trazo de un icono: un `path` o un círculo, sobre una cuadrícula de 24 × 24. */
export type IconShape = { d: string } | { cx: number; cy: number; r: number };

/** Nombres de los iconos de la app. */
export type IconName = keyof typeof ICONS;

/** Iconos dibujados con trazo de 2 px, redondeados, en `currentColor`. */
export const ICONS = {
  inicio: [{ d: "M3 10.5 12 3l9 7.5V20a1 1 0 0 1-1 1h-5v-6H9v6H4a1 1 0 0 1-1-1z" }],
  ventas: [
    { d: "M2 3h3l2.4 11.2a1 1 0 0 0 1 .8h9.7a1 1 0 0 0 1-.8L21 7H6" },
    { cx: 9, cy: 20, r: 1.5 },
    { cx: 18, cy: 20, r: 1.5 },
  ],
  inventario: [{ d: "M21 8 12 3 3 8v8l9 5 9-5zM3 8l9 5 9-5M12 13v8" }],
  clientes: [
    { cx: 9, cy: 8, r: 3.5 },
    { d: "M2.5 20a6.5 6.5 0 0 1 13 0M16 4.5a3.5 3.5 0 0 1 0 7M18 14.5a6.5 6.5 0 0 1 3.5 5.5" },
  ],
  facturas: [{ d: "M14 3H6a1 1 0 0 0-1 1v16a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1V8zM14 3v5h5M9 13h6M9 17h6" }],
  configuracion: [
    { d: "M4 6h9M17 6h3M4 12h3M11 12h9M4 18h11M19 18h1" },
    { cx: 15, cy: 6, r: 2 },
    { cx: 9, cy: 12, r: 2 },
    { cx: 17, cy: 18, r: 2 },
  ],
  mas: [{ d: "M4 6h16M4 12h16M4 18h16" }],
  salir: [{ d: "M9 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4M16 17l5-5-5-5M21 12H9" }],
  cerrar: [{ d: "M6 6l12 12M18 6 6 18" }],
  telefono: [{ d: "M8 2h8a2 2 0 0 1 2 2v16a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2zM11 18h2" }],
  anterior: [{ d: "m15 18-6-6 6-6" }],
  siguiente: [{ d: "m9 18 6-6-6-6" }],
  vacio: [{ d: "M4 13h4l2 3h4l2-3h4M5.5 6h13L21 13v6a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1v-6z" }],
  agregar: [{ d: "M12 5v14M5 12h14" }],
  menos: [{ d: "M5 12h14" }],
  listo: [{ d: "m5 12 5 5 9-10" }],
  imprimir: [
    { d: "M6 9V3h12v6M6 18H4a1 1 0 0 1-1-1v-6a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2v6a1 1 0 0 1-1 1h-2M6 14h12v7H6z" },
  ],
  quitar: [{ d: "M4 7h16M10 11v6M14 11v6M5 7l1 13a1 1 0 0 0 1 1h10a1 1 0 0 0 1-1l1-13M9 7V4h6v3" }],
  buscar: [{ cx: 11, cy: 11, r: 7 }, { d: "m20 20-3.5-3.5" }],
  movimientos: [{ d: "M7 4v16M3 8l4-4 4 4M17 20V4M13 16l4 4 4-4" }],
  historial: [{ cx: 12, cy: 12, r: 9 }, { d: "M12 7v5l3 2" }],
  ajustar: [{ d: "M4 20v-6M4 10V4M12 20v-8M12 8V4M20 20v-4M20 12V4M1 14h6M9 8h6M17 16h6" }],
  descargar: [{ d: "M12 3v12M7 10l5 5 5-5M4 19h16" }],
  subir: [{ d: "M12 21V9M7 14l5-5 5 5M4 5h16" }],
  compartir: [
    { cx: 18, cy: 5, r: 3 },
    { cx: 6, cy: 12, r: 3 },
    { cx: 18, cy: 19, r: 3 },
    { d: "m8.6 13.5 6.8 4" },
    { d: "m15.4 6.5-6.8 4" },
  ],
  aviso: [{ d: "M12 3 2 20h20z" }, { d: "M12 10v4" }, { d: "M12 17h.01" }],
  linterna: [{ d: "M7 3h10v4l-2 3v10a1 1 0 0 1-1 1h-4a1 1 0 0 1-1-1V10L7 7z" }, { d: "M7 7h10" }, { d: "M12 13v2" }],
  escanear: [
    {
      d: "M4 8V5a1 1 0 0 1 1-1h3M16 4h3a1 1 0 0 1 1 1v3M20 16v3a1 1 0 0 1-1 1h-3M8 20H5a1 1 0 0 1-1-1v-3M8 9v6M12 9v6M16 9v6",
    },
  ],
} satisfies Record<string, IconShape[]>;
