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

function keySymbols(raw: string): string {
  const symbols = crockfordSymbols(raw.startsWith(KEY_PREFIX) ? raw.slice(KEY_PREFIX.length) : raw);
  const repeatsPrefix = symbols.length > KEY_SYMBOLS && symbols.startsWith(KEY_PREFIX);
  return (repeatsPrefix ? symbols.slice(KEY_PREFIX.length) : symbols).slice(0, KEY_SYMBOLS);
}

/**
 * Da formato a la clave mientras se escribe: `MC-XXXXX-XXXXX-XXXXX-XXXXX`. Acepta la clave con o sin `MC`, y
 * también pegada completa detrás de un `MC-` ya escrito.
 */
export function formatActivationKey(input: string): string {
  const raw = input.trim().toUpperCase();
  if (raw !== "" && `${KEY_PREFIX}-`.startsWith(raw)) return raw;
  const symbols = keySymbols(raw);
  return symbols === "" ? "" : `${KEY_PREFIX}-${group(symbols, KEY_GROUP)}`;
}

/**
 * Posición del cursor tras dar formato: detrás del mismo texto que tenía delante, ya con formato. Así escribir o
 * borrar en medio de la clave no manda el cursor al final.
 */
export function caretAfterFormat(value: string, caret: number, format: (raw: string) => string): number {
  return Math.min(format(value.slice(0, caret)).length, format(value).length);
}

/** Código de un QR de vínculo: acepta el enlace completo `…/vincular#c=<código>` o el código solo. */
export function linkCodeFromScan(scanned: string): string {
  const hash = scanned.indexOf("#");
  const code = hash < 0 ? scanned : (new URLSearchParams(scanned.slice(hash + 1)).get("c") ?? "");
  return formatLinkCode(code);
}

/** Da formato al código de vínculo: `XXXX-XXXX`. */
export function formatLinkCode(input: string): string {
  return group(crockfordSymbols(input).slice(0, LINK_CODE_SYMBOLS), LINK_CODE_GROUP);
}
