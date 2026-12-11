import type { ProductBody } from "../../api/generated/ProductBody";
import { formatInteger } from "../../ui/number-input";
import type { ScanOutcome } from "../../ui/scan/scan-queue";
import type { AddResult } from "./cart/cart.types";
import type { PendingState } from "./sale-store";

/** Por qué un escaneo no puede tocar la venta ahora; `null` si puede. */
export function scanBlockedOutcome(reviewOpen: boolean, pending: PendingState): ScanOutcome | null {
  if (pending !== "none") {
    return { status: "no-target", message: "Hay un cobro sin confirmar. Compruébalo antes de escanear." };
  }
  if (reviewOpen) return { status: "no-target", message: "Termina el cobro antes de escanear otro producto." };
  return null;
}

/** Resultado de agregar el producto escaneado, con los textos de 1.x. */
export function addOutcome(product: ProductBody, result: AddResult, inCart: number): ScanOutcome {
  if (!product.active) return { status: "no-stock", message: `${product.name} está desactivado.` };
  if (result === "added")
    return { status: "added", message: `${product.name} · ${formatInteger(inCart)} en el carrito` };
  if (result === "no_stock") return { status: "no-stock", message: `Sin stock: ${product.name}` };
  if (result === "max_reached") {
    return { status: "no-stock", message: `Sin stock: ${product.name} · ${formatInteger(inCart)} en el carrito` };
  }
  return { status: "no-target", message: "La venta llegó al máximo de productos distintos. Cóbrala y empieza otra." };
}

/** Código que no corresponde a ningún producto. */
export function notFoundOutcome(code: string): ScanOutcome {
  return { status: "not-found", message: `No hay ningún producto con el código ${code}` };
}
