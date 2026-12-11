import { platform } from "./runtime";

/** Indica si esta plataforma puede imprimir. En Android llega con T-063: hasta entonces el botón se oculta. */
export function canPrint(): boolean {
  return platform() !== "android";
}

/** Abre el diálogo de impresión del sistema (web y Windows). */
export function printPage(): void {
  if (canPrint()) window.print();
}
