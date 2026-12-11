import { formatRate } from "../../ui/money";
import { formatUsd } from "../../ui/money-format";
import type { CartLine } from "./cart";

/** Valores con los que se armó la venta: precios, tasa e IVA. */
export type SaleBasis = { prices: Map<string, number>; rate: number | null; taxPercent: number | null };

/** Cambio de precio de una línea, para avisarlo en ella. */
export type PriceChange = { productId: string; notice: string; summary: string };

const percentFormat = new Intl.NumberFormat("es-VE", { maximumFractionDigits: 2 });

/** Precios, tasa e IVA de ahora. */
export function captureBasis(lines: readonly CartLine[], rate: number | null, taxPercent: number | null): SaleBasis {
  return { prices: new Map(lines.map((line) => [line.product_id, line.price_usd_cents])), rate, taxPercent };
}

/** Precios que cambiaron entre `before` y las líneas actuales. */
export function priceChanges(before: SaleBasis, lines: readonly CartLine[]): PriceChange[] {
  const changes: PriceChange[] = [];
  for (const line of lines) {
    const previous = before.prices.get(line.product_id);
    if (previous === undefined || previous === line.price_usd_cents) continue;
    const change = `antes ${formatUsd(previous)}, ahora ${formatUsd(line.price_usd_cents)}`;
    changes.push({
      productId: line.product_id,
      notice: `El precio cambió: ${change}.`,
      summary: `${line.name}: ${change}`,
    });
  }
  return changes;
}

/** Texto del cambio de tasa, o `null` si no cambió. */
export function rateChange(before: number | null, after: number | null): string | null {
  if (before === null || after === null || before === after) return null;
  return `Tasa: antes Bs ${formatRate(before)}, ahora Bs ${formatRate(after)} por $`;
}

/** Texto del cambio de IVA, o `null` si no cambió. */
export function taxChange(before: number | null, after: number | null): string | null {
  if (before === null || after === null || before === after) return null;
  return `IVA: antes ${percentFormat.format(before)} %, ahora ${percentFormat.format(after)} %`;
}

/** Todo lo que cambió desde `before`: precios, tasa e IVA. */
export function basisChanges(before: SaleBasis, after: SaleBasis, lines: readonly CartLine[]): string[] {
  const texts = priceChanges(before, lines).map((change) => change.summary);
  const rate = rateChange(before.rate, after.rate);
  const tax = taxChange(before.taxPercent, after.taxPercent);
  return [...texts, ...(rate ? [rate] : []), ...(tax ? [tax] : [])];
}
