import { showToast } from "./toast";

const WELCOME_KEY = "mc.bienvenida";

/** Recuerda, hasta la página siguiente, el negocio al que este dispositivo acaba de entrar. */
export function rememberWelcome(businessName: string): void {
  sessionStorage.setItem(WELCOME_KEY, businessName);
}

/** Texto del aviso de entrada: dice a qué negocio se entró. */
export function welcomeMessage(businessName: string): string {
  return `Entraste a «${businessName}»`;
}

/** Muestra una sola vez a qué negocio se entró, para que un enlace de vínculo ajeno no pase inadvertido. */
export function showWelcome(): void {
  const businessName = sessionStorage.getItem(WELCOME_KEY);
  if (businessName === null) return;
  sessionStorage.removeItem(WELCOME_KEY);
  showToast(welcomeMessage(businessName), "info");
}
