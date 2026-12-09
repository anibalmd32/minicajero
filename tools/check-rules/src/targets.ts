import type { CheckTargets } from "./source-files";

const EXCLUDE_PREFIX = "--exclude=";

/** Convierte los argumentos de la línea de órdenes en carpetas a revisar y a excluir. */
export function parseTargets(args: string[]): CheckTargets {
  const include = args.filter((arg) => !arg.startsWith(EXCLUDE_PREFIX));
  const exclude = args.filter((arg) => arg.startsWith(EXCLUDE_PREFIX)).map((arg) => arg.slice(EXCLUDE_PREFIX.length));
  if (include.length === 0)
    throw new Error("Indica al menos una carpeta: bun tools/check-rules/src/index.ts <carpeta>…");
  return { include, exclude };
}
