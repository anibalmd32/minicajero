import type { CheckTargets } from "./source-files";

const EXCLUDE_PREFIX = "--exclude=";
const RUST_LENGTH_ONLY = "--rust-length-only";

export type CheckOptions = CheckTargets & {
  rustLengthOnly: boolean;
};

/** Convierte los argumentos de la línea de órdenes en carpetas a revisar, a excluir y opciones. */
export function parseTargets(args: string[]): CheckOptions {
  const paths = args.filter((arg) => arg !== RUST_LENGTH_ONLY);
  const include = paths.filter((arg) => !arg.startsWith(EXCLUDE_PREFIX));
  const exclude = paths.filter((arg) => arg.startsWith(EXCLUDE_PREFIX)).map((arg) => arg.slice(EXCLUDE_PREFIX.length));
  if (include.length === 0)
    throw new Error("Indica al menos una carpeta: bun tools/check-rules/src/index.ts <carpeta>…");
  return { include, exclude, rustLengthOnly: args.includes(RUST_LENGTH_ONLY) };
}
