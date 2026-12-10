function required<T extends Element>(root: ParentNode, selector: string, type: new () => T): T {
  const element = root.querySelector(selector);
  if (!(element instanceof type)) throw new Error(`Falta el elemento ${selector}`);
  return element;
}

/** Elementos de la página de muestra que usa su script. */
export function sampleElements(root: ParentNode = document) {
  const form = required(root, "#cliente-formulario", HTMLFormElement);
  const submit = required(form, "button[type=submit]", HTMLButtonElement);
  return {
    opener: required(root, "#nuevo-cliente", HTMLButtonElement),
    toastButton: required(root, "#probar-aviso", HTMLButtonElement),
    sessionButton: required(root, "#consultar-sesion", HTMLButtonElement),
    sessionOutput: required(root, "#sesion-resultado", HTMLElement),
    customer: {
      dialog: required(root, "#cliente-dialogo", HTMLDialogElement),
      form,
      error: required(root, "#cliente-error", HTMLElement),
      submit,
      spinner: required(submit, ".loading", HTMLElement),
    },
  };
}
