function required<T extends Element>(root: ParentNode, selector: string, type: abstract new () => T): T {
  const element = root.querySelector(selector);
  if (!(element instanceof type)) throw new Error(`Falta el elemento ${selector}`);
  return element;
}

/** Elementos de la página de muestras que usa su script. */
export function sampleElements(root: ParentNode = document) {
  return {
    customerDialog: required(root, "#cliente-dialogo", HTMLDialogElement),
    customerForm: required(root, "#cliente-formulario", HTMLFormElement),
    list: required(root, "#lista-muestra", HTMLElement),
    rowTemplate: required(root, "#fila-producto", HTMLTemplateElement),
    voidButton: required(root, "#anular-prueba", HTMLButtonElement),
    offlineButton: required(root, "#ver-sin-conexion", HTMLButtonElement),
    sessionButton: required(root, "#consultar-sesion", HTMLButtonElement),
    sessionOutput: required(root, "#sesion-resultado", HTMLElement),
    eventLog: required(root, "#eventos", HTMLElement),
  };
}
