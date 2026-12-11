import type { Dashboard } from "../../api/generated/Dashboard";

/** Paso de la primera ejecución. */
export type SetupStep = { title: string; text: string; done: boolean; href: string; action: string };

/** Pasos de la primera ejecución, como 1.x. */
export function setupSteps(setup: Dashboard["setup"]): SetupStep[] {
  return [
    {
      title: "Configura tu negocio",
      text: "Nombre, RIF, dirección e IVA que saldrán en tus facturas.",
      done: setup.business_configured,
      href: "/configuracion",
      action: "Configurar",
    },
    {
      title: "Agrega tus productos",
      text: "Registra cada producto con su precio en dólares y su stock.",
      done: setup.products > 0,
      href: "/inventario?nuevo=1",
      action: "Agregar producto",
    },
    {
      title: "Haz tu primera venta",
      text: "Elige productos, cliente y si es de contado o fiado.",
      done: setup.invoices > 0,
      href: "/ventas",
      action: "Vender",
    },
  ];
}

/** Los pasos se muestran hasta completarlos todos. */
export function showsSetup(setup: Dashboard["setup"]): boolean {
  return setupSteps(setup).some((step) => !step.done);
}
