import { requiredElement } from "../../ui/dom";

/** Elementos de Inicio que usa su script. */
export function dashboardElements(root: ParentNode = document) {
  return {
    page: requiredElement(root, "#inicio", HTMLElement),
    business: requiredElement(root, "#inicio-negocio", HTMLElement),
    date: requiredElement(root, "#inicio-fecha", HTMLElement),
    error: requiredElement(root, "#inicio-error", HTMLElement),
    errorText: requiredElement(root, "#inicio-error-texto", HTMLElement),
    retry: requiredElement(root, "#inicio-reintentar", HTMLButtonElement),
    setup: requiredElement(root, "#inicio-pasos", HTMLElement),
    stepTemplate: requiredElement(root, "#paso-inicio", HTMLTemplateElement),
    today: requiredElement(root, "#kpi-hoy", HTMLAnchorElement),
    month: requiredElement(root, "#kpi-mes", HTMLAnchorElement),
    debt: requiredElement(root, "#kpi-deuda", HTMLAnchorElement),
    stock: requiredElement(root, "#kpi-stock", HTMLAnchorElement),
    chart: requiredElement(root, "[data-grafica]", HTMLElement),
    chartTotal: requiredElement(root, "#grafica-total", HTMLElement),
    chartEmpty: requiredElement(root, "#grafica-vacia", HTMLElement),
    dayTemplate: requiredElement(root, "#dia-grafica", HTMLTemplateElement),
    debtors: requiredElement(root, "[data-deudores]", HTMLElement),
    debtorsEmpty: requiredElement(root, "#deudores-vacio", HTMLElement),
    debtorTemplate: requiredElement(root, "#fila-deudor", HTMLTemplateElement),
    movements: requiredElement(root, "[data-movimientos]", HTMLElement),
    movementsEmpty: requiredElement(root, "#movimientos-vacio", HTMLElement),
    movementTemplate: requiredElement(root, "#fila-movimiento-inicio", HTMLTemplateElement),
  };
}

/** Elementos de Inicio. */
export type DashboardElements = ReturnType<typeof dashboardElements>;
