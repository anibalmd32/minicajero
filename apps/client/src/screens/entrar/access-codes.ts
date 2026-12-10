const ALPHABET = "0123456789ABCDEFGHJKMNPQRSTVWXYZ";
const KEY_PREFIX = "MC";
const KEY_SYMBOLS = 20;
const KEY_GROUP = 5;
const LINK_CODE_SYMBOLS = 8;
const LINK_CODE_GROUP = 4;

function toSymbol(character: string): string {
  const upper = character.toUpperCase();
  if (upper === "O") return "0";
  if (upper === "I" || upper === "L") return "1";
  return ALPHABET.includes(upper) ? upper : "";
}

/** Símbolos de Crockford de un texto escrito a mano: mayúsculas, O → 0, I y L → 1, sin guiones ni espacios. */
export function crockfordSymbols(input: string): string {
  return [...input].map(toSymbol).join("");
}

function group(symbols: string, size: number): string {
  return symbols.match(new RegExp(`.{1,${size}}`, "g"))?.join("-") ?? "";
}

/** Da formato a la clave mientras se escribe: `MC-XXXXX-XXXXX-XXXXX-XXXXX`. Acepta la clave con o sin `MC`. */
export function formatActivationKey(input: string): string {
  const raw = input.trim().toUpperCase();
  if (raw !== "" && `${KEY_PREFIX}-`.startsWith(raw)) return raw;
  const withoutPrefix = raw.startsWith(KEY_PREFIX) ? raw.slice(KEY_PREFIX.length) : raw;
  const symbols = crockfordSymbols(withoutPrefix).slice(0, KEY_SYMBOLS);
  return symbols === "" ? "" : `${KEY_PREFIX}-${group(symbols, KEY_GROUP)}`;
}

/** Da formato al código de vínculo: `XXXX-XXXX`. */
export function formatLinkCode(input: string): string {
  return group(crockfordSymbols(input).slice(0, LINK_CODE_SYMBOLS), LINK_CODE_GROUP);
}
