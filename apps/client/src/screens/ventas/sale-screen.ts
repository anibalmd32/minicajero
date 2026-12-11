import type { ProductBody } from "../../api/generated/ProductBody";
import type { SaleElements } from "./elements";
import type { LineMarks } from "./line-marks";
import type { SaleBasis } from "./sale-basis";
import type { StoredSale } from "./sale-store";

/** Tono de la línea de estado del buscador. */
export type StatusTone = "success" | "warning" | "error";

/** Estado mutable de la pantalla de ventas. */
export type SaleState = {
  sale: StoredSale;
  marks: LineMarks;
  taxPercent: number | null;
  settingsFailed: boolean;
  results: ProductBody[];
  resultsQuery: string | null;
  resultsTotal: number;
  activeIndex: number;
  reviewBasis: SaleBasis | null;
};

/**
 * Lo que comparten los módulos de la pantalla. `render` y `renderResults` agrupan los redibujados por cuadro;
 * `cartChanged` es el camino de un cambio hecho por el operador: guarda y repinta sin tocar la clave del cobro.
 * `saved` guarda y repinta un cambio que llegó de otro dispositivo. Editar el carrito nunca descarta la clave:
 * solo la suelta una respuesta clara del servidor.
 */
export type SaleScreen = {
  elements: SaleElements;
  state: SaleState;
  render: () => void;
  renderResults: () => void;
  status: (message: string, tone: StatusTone) => void;
  cartChanged: () => void;
  saved: () => void;
  showAlert: (message: string | null) => void;
};
