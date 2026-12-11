const WEDGE_MIN_CHARS = 5;
const WEDGE_MAX_INTERVAL_MS = 50;

/**
 * Detecta el Enter final de un lector USB (teclado en cuña): una ráfaga de caracteres muy seguidos que termina en
 * Enter. Un humano no escribe tan rápido; el lector sí. Sirve para que un código leído no envíe un formulario.
 */
export function createWedgeGuard(now: () => number = Date.now) {
  let previous = 0;
  let streak = 0;
  return {
    noteKey(): void {
      const at = now();
      streak = at - previous <= WEDGE_MAX_INTERVAL_MS ? streak + 1 : 1;
      previous = at;
    },
    isWedgeEnter(): boolean {
      return streak >= WEDGE_MIN_CHARS;
    },
  };
}
