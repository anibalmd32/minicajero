/** Aviso de `/vincular` cuando el dispositivo ya está en un negocio: vincularlo lo saca de él. */
export function currentBusinessNotice(businessName: string): string {
  return `Este dispositivo ya está en «${businessName}». Si lo vinculas con este código, sale de ese negocio y entra al negocio del código.`;
}
