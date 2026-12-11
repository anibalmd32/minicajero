import type { SaleScreen } from "./sale-screen";

function anyModalOpen(): boolean {
  return document.querySelector("dialog[open]") !== null;
}

/**
 * Atajos de 1.x: F2 vuelve a la búsqueda y F4 (o Ctrl+Enter) cobra. Con un modal abierto no hacen nada: un F4
 * repetido no abre otra revisión ni envía dos veces.
 */
export function bindShortcuts(screen: SaleScreen, charge: () => void): void {
  document.addEventListener("keydown", (event) => {
    const isCharge = event.key === "F4" || (event.key === "Enter" && (event.ctrlKey || event.metaKey));
    if (event.key !== "F2" && !isCharge) return;
    event.preventDefault();
    if (anyModalOpen() || event.repeat) return;
    if (isCharge) {
      charge();
      return;
    }
    screen.elements.searchInput.focus();
    screen.elements.searchInput.select();
  });
}
