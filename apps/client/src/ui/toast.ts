export type ToastKind = "success" | "error" | "warning" | "info";

const CONTAINER_ID = "toasts";
const DURATION_MS: Record<ToastKind, number> = { success: 4000, info: 4000, warning: 6000, error: 7000 };

const ALERT_CLASS_BY_KIND: Record<ToastKind, string> = {
  success: "alert-success",
  error: "alert-error",
  warning: "alert-warning",
  info: "alert-info",
};

/** Clases daisyUI de un aviso según su tipo. */
export function toastClasses(kind: ToastKind): string {
  return `alert ${ALERT_CLASS_BY_KIND[kind]} max-w-[min(28rem,calc(100vw-2rem))] whitespace-normal font-semibold`;
}

/** Tiempo en pantalla: los errores y advertencias duran más para poder leerlos. */
export function toastDuration(kind: ToastKind): number {
  return DURATION_MS[kind];
}

function toastContainer(): HTMLElement {
  const existing = document.getElementById(CONTAINER_ID);
  if (existing) return existing;
  const container = document.createElement("div");
  container.id = CONTAINER_ID;
  container.className = "toast toast-top toast-center z-[70] lg:toast-bottom lg:toast-end";
  document.body.append(container);
  return container;
}

/** Enlace opcional de un aviso: «Imprimir» tras cobrar. */
export type ToastAction = { label: string; href: string };

const ACTION_DURATION_MS = 9000;

function actionLink(action: ToastAction): HTMLAnchorElement {
  const link = document.createElement("a");
  link.className = "btn btn-sm btn-outline border-current";
  link.href = action.href;
  link.textContent = action.label;
  return link;
}

function buildToast(message: string, kind: ToastKind, action?: ToastAction): HTMLElement {
  const toast = document.createElement("div");
  toast.className = toastClasses(kind);
  toast.dataset.kind = kind;
  toast.setAttribute("role", kind === "error" || kind === "warning" ? "alert" : "status");
  const text = document.createElement("span");
  text.textContent = message;
  toast.append(text);
  if (action) toast.append(actionLink(action));
  return toast;
}

/** Muestra un aviso breve que se cierra solo. Un aviso nuevo reemplaza al anterior del mismo tipo. Con enlace dura más. */
export function showToast(message: string, kind: ToastKind = "success", action?: ToastAction): void {
  const container = toastContainer();
  for (const previous of container.querySelectorAll<HTMLElement>(`[data-kind="${kind}"]`)) previous.remove();
  const toast = buildToast(message, kind, action);
  container.append(toast);
  window.setTimeout(() => toast.remove(), action ? ACTION_DURATION_MS : toastDuration(kind));
}
