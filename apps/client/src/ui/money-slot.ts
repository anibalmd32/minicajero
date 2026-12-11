import { renderMoneyElement } from "./money-render";

/**
 * Fija el monto de los `[data-money]` de `root` y lo pinta. `bsCents` fija los Bs (snapshot o suma ya calculada);
 * sin él, los Bs salen de la tasa vigente y siguen sus cambios. `rate` fija la tasa de una factura.
 */
export function setMoney(root: ParentNode, usdCents: number, bsCents?: number | null, rate?: number): void {
  for (const money of root.querySelectorAll<HTMLElement>("[data-money]")) {
    money.dataset.usdCents = String(usdCents);
    if (bsCents === undefined || bsCents === null) delete money.dataset.bsCents;
    else money.dataset.bsCents = String(bsCents);
    if (rate === undefined) delete money.dataset.rate;
    else money.dataset.rate = String(rate);
    renderMoneyElement(money);
  }
}
