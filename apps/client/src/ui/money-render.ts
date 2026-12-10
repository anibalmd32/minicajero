import { bsCentsOf, moneyText } from "./money";
import { currentRate, displayCurrency, MONEY_CHANGE_EVENT } from "./money-preferences";

function optionalNumber(value: string | undefined): number | undefined {
  return value === undefined || value === "" ? undefined : Number(value);
}

/** Pinta un monto `[data-money]` con la moneda principal y la tasa vigentes. */
export function renderMoneyElement(element: HTMLElement): void {
  const usdCents = Number(element.dataset.usdCents);
  const snapshot = optionalNumber(element.dataset.bsCents);
  const fixedRate = optionalNumber(element.dataset.rate);
  const rate = fixedRate ?? currentRate();
  const currency =
    element.dataset.currency === "VES" || element.dataset.currency === "USD"
      ? element.dataset.currency
      : displayCurrency();
  const text = moneyText(usdCents, bsCentsOf(usdCents, rate, snapshot), currency);
  const primary = element.querySelector("[data-primary]");
  const secondary = element.querySelector("[data-secondary]");
  if (primary) primary.textContent = text.primary;
  if (secondary) secondary.textContent = text.secondary;
}

/** Pinta todos los montos de `root`. */
export function renderMoney(root: ParentNode = document): void {
  for (const element of root.querySelectorAll<HTMLElement>("[data-money]")) renderMoneyElement(element);
}

/** Vuelve a pintar los montos cada vez que cambian la moneda o la tasa. */
export function keepMoneyUpdated(): void {
  window.addEventListener(MONEY_CHANGE_EVENT, () => renderMoney());
  renderMoney();
}
