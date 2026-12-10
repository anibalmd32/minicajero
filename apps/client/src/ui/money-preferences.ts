import type { DisplayCurrency } from "./money";

/** Evento de `window` cuando cambian la moneda principal o la tasa vigente. */
export const MONEY_CHANGE_EVENT = "mc:dinero";

const CURRENCY_CACHE_KEY = "mc.moneda";

let rate: number | null = null;
let currency: DisplayCurrency = readCachedCurrency();

function readCachedCurrency(): DisplayCurrency {
  if (typeof localStorage === "undefined") return "USD";
  return localStorage.getItem(CURRENCY_CACHE_KEY) === "VES" ? "VES" : "USD";
}

function announce(): void {
  window.dispatchEvent(new Event(MONEY_CHANGE_EVENT));
}

/** Moneda principal de la pantalla. */
export function displayCurrency(): DisplayCurrency {
  return currency;
}

/** Tasa vigente, o `null` si aún no se conoce. */
export function currentRate(): number | null {
  return rate;
}

/** Fija la moneda principal (viene de la configuración del negocio) y la recuerda para la próxima carga. */
export function setDisplayCurrency(next: DisplayCurrency): void {
  localStorage.setItem(CURRENCY_CACHE_KEY, next);
  if (next === currency) return;
  currency = next;
  announce();
}

/** Fija la tasa vigente. */
export function setCurrentRate(next: number | null): void {
  if (next === rate) return;
  rate = next;
  announce();
}
